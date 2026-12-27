# Redis Engineering: implementation patterns

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Implementation patterns

Lock with token, release safely and pass a fencing token downstream:
```text
SET lock:invoice:42 <random-token> NX PX 30000
INCR fence:invoice:42                    -> fencing token sent with each write to the protected store
EVAL "if redis.call('GET', KEYS[1]) == ARGV[1] then return redis.call('DEL', KEYS[1]) else return 0 end" 1 lock:invoice:42 <random-token>
```
The protected store must reject writes carrying a fencing token lower than one it has already seen; without that, pauses or clock jumps can let two holders act.

Fixed-window rate limiter in one round trip (keys co-located with a hash tag):
```lua
-- KEYS[1] = rl:{user:42}:<window>, ARGV[1] = limit, ARGV[2] = window seconds
local n = redis.call('INCR', KEYS[1])
if n == 1 then redis.call('EXPIRE', KEYS[1], ARGV[2]) end
if n > tonumber(ARGV[1]) then return 0 end
return 1
```

Optimistic check-and-set:
```text
WATCH account:{42}:balance
GET account:{42}:balance          -> compute new value in the client
MULTI
SET account:{42}:balance <new>
EXEC                              -> nil reply means another client changed the key: retry
```

Stream consumer group:
```text
XADD orders MAXLEN ~ 1000000 * id 981 total 42.50
XGROUP CREATE orders billing $ MKSTREAM
XREADGROUP GROUP billing worker-1 COUNT 50 BLOCK 5000 STREAMS orders >
XACK orders billing <entry-id>
XAUTOCLAIM orders billing worker-2 60000 0-0 COUNT 50      # reclaim messages idle for 60 s
```
Detailed procedures are in the reference files.
