# Worked Specification: Mutual Exclusion from Informal Requirement to Checked Model

This walk-through takes one small concurrency problem through the whole formal-methods loop: informal requirement, state model, invariants and liveness properties, a model with a seeded bug, a counterexample, a corrected model, and a link back to implementation tests. The Python model checker and property-based test were executed (Python 3.14, Hypothesis 6.x). The TLA+ and Alloy texts were reviewed line by line but **not** run through their tools in this environment; treat them as illustrative and run them before relying on them.

## 1. Requirement

Two worker processes share a resource (for example, a file that must not be written concurrently). Requirements:
- **R1 (safety):** at most one process is in the critical section at any time.
- **R2 (liveness):** a process that wants to enter eventually enters, provided each process that is able to take a step eventually does (no process stays in the critical section forever).

Assumptions to state explicitly: reads and writes of each shared variable are atomic; the scheduler may interleave steps arbitrarily; processes do not fail inside the critical section.

## 2. A first design and its bug

Naive design: check whether the other process has raised its flag; if not, raise your own and enter.

### Explicit-state checker (executed)
A breadth-first search over all reachable states is the essence of explicit-state model checking. It returns the shortest trace to a violating state.

```python
from collections import deque

def naive_steps(state, p):
    pc, flag = list(state[0]), list(state[1])
    o = 1 - p
    if pc[p] == "idle":
        pc[p] = "check"
    elif pc[p] == "check":
        if flag[o]:
            return None                     # blocked; wait
        pc[p] = "set"
    elif pc[p] == "set":
        flag[p] = True; pc[p] = "cs"
    elif pc[p] == "cs":
        flag[p] = False; pc[p] = "idle"
    return (tuple(pc), tuple(flag))

def peterson_steps(state, p):
    pc, flag, turn = list(state[0]), list(state[1]), state[2]
    o = 1 - p
    if pc[p] == "idle":
        flag[p] = True; pc[p] = "setturn"
    elif pc[p] == "setturn":
        turn = o; pc[p] = "wait"
    elif pc[p] == "wait":
        if flag[o] and turn != p:
            return None
        pc[p] = "cs"
    elif pc[p] == "cs":
        flag[p] = False; pc[p] = "idle"
    return (tuple(pc), tuple(flag), turn)

def check(init, step, invariant):
    parent, frontier = {init: None}, deque([init])
    while frontier:
        s = frontier.popleft()
        if not invariant(s):
            trace = []
            while s is not None:
                trace.append(s); s = parent[s]
            return len(parent), list(reversed(trace))
        successors = [n for p in (0, 1) if (n := step(s, p)) is not None]
        if not successors:
            return len(parent), ["DEADLOCK", s]
        for n in successors:
            if n not in parent:
                parent[n] = s; frontier.append(n)
    return len(parent), None

mutex = lambda s: not (s[0][0] == "cs" and s[0][1] == "cs")

n, trace = check((("idle", "idle"), (False, False)), naive_steps, mutex)
print("naive:", n, "states explored; counterexample:")
for s in trace:
    print("  ", s)
assert trace is not None

n, trace = check((("idle", "idle"), (False, False), 0), peterson_steps, mutex)
print("peterson:", n, "reachable states; violation:", trace)
assert trace is None
```
Observed: the naive design violates mutual exclusion with a seven-state trace (six steps) - both processes pass the check while both flags are still down, then both set their flags and enter. The corrected design (next section) explored 20 reachable states with no violation and no deadlock.

This is the general pattern: the bug needs a specific interleaving that ordinary tests rarely hit, while exhaustive exploration of a small model finds it immediately and returns a minimal explanation.

## 3. Corrected design in TLA+ (illustrative, not run here)

The corrected protocol raises the flag first, then gives priority to the other process with a shared turn variable, and waits while the other is interested and has priority.

```tla
---- MODULE Peterson ----
EXTENDS Naturals
VARIABLES pc, flag, turn
vars == <<pc, flag, turn>>
Procs == {0, 1}
Other(p) == 1 - p

Init == /\ pc = [p \in Procs |-> "idle"]
        /\ flag = [p \in Procs |-> FALSE]
        /\ turn = 0

Request(p) == /\ pc[p] = "idle"
              /\ flag' = [flag EXCEPT ![p] = TRUE]
              /\ pc' = [pc EXCEPT ![p] = "setturn"]
              /\ UNCHANGED turn
SetTurn(p) == /\ pc[p] = "setturn"
              /\ turn' = Other(p)
              /\ pc' = [pc EXCEPT ![p] = "wait"]
              /\ UNCHANGED flag
Enter(p)   == /\ pc[p] = "wait"
              /\ (~flag[Other(p)] \/ turn = p)
              /\ pc' = [pc EXCEPT ![p] = "cs"]
              /\ UNCHANGED <<flag, turn>>
Exit(p)    == /\ pc[p] = "cs"
              /\ flag' = [flag EXCEPT ![p] = FALSE]
              /\ pc' = [pc EXCEPT ![p] = "idle"]
              /\ UNCHANGED turn

Next == \E p \in Procs : Request(p) \/ SetTurn(p) \/ Enter(p) \/ Exit(p)
Fairness == \A p \in Procs : WF_vars(SetTurn(p)) /\ WF_vars(Enter(p)) /\ WF_vars(Exit(p))
Spec == Init /\ [][Next]_vars /\ Fairness

TypeOK == /\ pc \in [Procs -> {"idle", "setturn", "wait", "cs"}]
          /\ flag \in [Procs -> BOOLEAN]
          /\ turn \in Procs
MutualExclusion == ~(pc[0] = "cs" /\ pc[1] = "cs")
EventuallyEnters == \A p \in Procs : (pc[p] = "wait") ~> (pc[p] = "cs")
====
```
Model checker configuration (illustrative):
```text
SPECIFICATION Spec
INVARIANTS TypeOK MutualExclusion
PROPERTIES EventuallyEnters
```

Review notes:
- Request is deliberately not under fairness: a process may stay idle forever, which models "does not want the resource".
- Weak fairness on SetTurn, Enter and Exit expresses "a process able to continue eventually does"; without it the liveness property fails trivially by stuttering.
- Mutating the spec is a useful sanity check: swap the order of Request and SetTurn (set turn before raising the flag) and the checker should report a mutual-exclusion violation. If a deliberately broken spec still passes, the property or model is too weak.
- The state space is tiny (the executed Python model of the same protocol has 20 states); real specs need explicit bounds on processes, messages and values, chosen so bugs are likely to show within them.

## 4. Linking the model to code

A model proves properties of the model, not of the code. Close the gap with tests that use the model's invariants as oracles. Stateful property-based testing generates random sequences of operations, checks invariants after each step, and shrinks failures to a minimal sequence. Executed example (Hypothesis 6.x) testing a bounded least-recently-used cache against a simple reference model:

```python
import unittest
from collections import OrderedDict
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

class LRUCache:
    def __init__(self, capacity):
        self.capacity, self.data = capacity, OrderedDict()
    def get(self, key):
        if key not in self.data:
            return None
        self.data.move_to_end(key)
        return self.data[key]
    def put(self, key, value):
        self.data[key] = value
        self.data.move_to_end(key)
        if len(self.data) > self.capacity:
            self.data.popitem(last=False)

class LRUMachine(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.cache, self.model = LRUCache(3), []        # model: list of (key, value), oldest first

    def _touch(self, key, value):
        self.model = [(k, v) for k, v in self.model if k != key] + [(key, value)]

    @rule(key=st.integers(0, 5), value=st.integers())
    def put(self, key, value):
        self.cache.put(key, value)
        self._touch(key, value)
        self.model = self.model[-3:]

    @rule(key=st.integers(0, 5))
    def get(self, key):
        expected = dict(self.model).get(key)
        assert self.cache.get(key) == expected
        if expected is not None:
            self._touch(key, expected)

    @invariant()
    def bounded_and_consistent(self):
        assert len(self.cache.data) <= 3
        assert list(self.cache.data.items()) == self.model

LRUMachine.TestCase.settings = settings(max_examples=200, stateful_step_count=30, deadline=None)
result = unittest.TextTestRunner(verbosity=0).run(
    unittest.defaultTestLoader.loadTestsFromTestCase(LRUMachine.TestCase))
assert result.wasSuccessful()
print("stateful property test passed")
```
Seeding a bug (for example, evicting the newest entry with popitem(last=True)) makes Hypothesis report a short failing sequence of put and get calls; this was confirmed while preparing the example.

## 5. Alloy view of a structural property (illustrative, not run here)

Structural rules (permissions, configuration, schema constraints) suit a relational model finder that searches all small instances.

```alloy
sig User {}
sig Group { members: set User }
sig Doc { owner: one User, readers: set Group }

pred canRead[u: User, d: Doc] { u = d.owner or u in d.readers.members }

assert OwnerCanRead { all d: Doc | canRead[d.owner, d] }
check OwnerCanRead for 5

-- An intended rule that is wrong: owners not in a reader group can still read.
assert OnlyGroupMembersRead { all u: User, d: Doc | canRead[u, d] implies u in d.readers.members }
check OnlyGroupMembersRead for 3
```
The first check should find no counterexample within the scope; the second should produce a small instance where a document's owner is not in any of its reader groups. Either the policy statement or the rule must change - a requirements question, which is the typical value of this kind of analysis.

## 6. Checklist for any specification

- Requirements restated as named invariants and temporal properties, each traceable to a requirement id.
- Assumptions (atomicity, failure model, fairness, bounds) written next to the model.
- Bounds justified; results reported as "no violation within bounds B", never as unqualified correctness.
- At least one deliberately broken variant shown to fail, so the properties are not vacuous.
- Counterexamples converted into regression tests against the implementation.
- Model and implementation kept in sync: owners, review on change, and conformance tests.
