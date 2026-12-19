# Process selection and routing

Select a value stream by the business outcome and trigger, not by department name alone. A task may cross several playbooks; use one primary playbook and attach relevant secondary ones as bounded sub-processes.

| User intent / trigger | Primary playbook | Common connected value streams |
|---|---|---|
| Set direction, annual priorities or respond to market change | Strategy to Execution | Data to Decision; Portfolio to Project Delivery; Risk to Control Assurance |
| Turn a customer problem into a market-ready offering | Idea to Product Launch | Requirement to Verified Delivery; Service Design to Operation; Lead to Cash |
| Deliver a defined requirement or technical change | Requirement to Verified Delivery | Change to Adoption; Service Design to Operation; Asset to Retirement |
| Respond to outage, breach, safety event or disruption | Incident to Restoration | Risk to Control Assurance; Change to Adoption; Knowledge to Capability |
| Acquire, price, contract, deliver and collect customer work | Lead to Cash | Contract to Obligation; Order to Fulfillment; Record to Report |
| Buy external goods/services and pay suppliers | Procure to Pay | Supplier to Performance; Asset to Retirement; Record to Report |
| Manage employee lifecycle and workforce capability | Hire to Retire | Knowledge to Capability; Change to Adoption; Risk to Control Assurance |
| Close books and produce financial reporting | Record to Report | Procure to Pay; Lead to Cash; Risk to Control Assurance |
| Resolve a customer request or complaint | Customer Issue to Resolution | Incident to Restoration; Knowledge to Capability; Service Design to Operation |
| Plan and execute manufacturing | Plan to Produce | Procure to Pay; Supplier to Performance; Order to Fulfillment |
| Fulfill an accepted customer order | Order to Fulfillment | Plan to Produce; Lead to Cash; Record to Report |
| Deploy a process, policy or technology change | Change to Adoption | Portfolio to Project Delivery; Knowledge to Capability; Incident to Restoration |
| Establish risk treatment and assurance | Risk to Control Assurance | Incident to Restoration; Asset to Retirement; Contract to Obligation |
| Make a data-backed business decision | Data to Decision | Strategy to Execution; Record to Report; Risk to Control Assurance |
| Negotiate and manage an agreement | Contract to Obligation | Lead to Cash; Procure to Pay; Supplier to Performance |
| Deliver a funded initiative | Portfolio to Project Delivery | Strategy to Execution; Requirement to Verified Delivery; Change to Adoption |
| Monitor a critical supplier | Supplier to Performance | Procure to Pay; Risk to Control Assurance; Incident to Restoration |
| Design or materially change a service | Service Design to Operation | Idea to Product Launch; Requirement to Verified Delivery; Incident to Restoration |
| Manage equipment, software or information assets | Asset to Retirement | Procure to Pay; Risk to Control Assurance; Record to Report |
| Build organizational or agent capability | Knowledge to Capability | Hire to Retire; Change to Adoption; Data to Decision |

## Routing rules

1. Identify the user's desired outcome, initiating event, process boundary and decision owner.
2. Select one primary playbook. Add secondary playbooks only where their triggers and deliverables are genuinely in scope.
3. Load `professional-foundations`, then the primary playbook's listed skills. Add further skills based on actual risk and complexity.
4. Determine whether parallel specialists are useful. Parallelize independent research or bounded deliverables; do not parallelize a single tightly coupled decision without an integration plan.
5. Assign one lead integrator, process owner, decision owner and reviewer as needed. An agent role does not itself grant authority.
6. Tailor the process to the applicable jurisdiction, organization size, risk, policy and maturity. Mark unavailable facts as unknown.
7. Obtain approvals at gates before external commitments or high-impact actions.
8. Verify the outcome, not merely the existence of artifacts.

## When no playbook fits
Use `professional-foundations` to classify the task, map its lifecycle, identify disciplines and design a bounded process. Record the new process proposal and add it only after review, source assessment and evaluation coverage. Do not force-fit an unrelated playbook.
