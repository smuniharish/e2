# Trade-term responsibility matrix

Implementation detail for the `logistics-management` skill. This is a conceptual summary written for planning; the official rules text governs, and contracts may vary the defaults. Freshness: based on the 2020 edition of the standard international delivery rules, the latest in force at review; confirm the edition named in each contract; last reviewed 2026-12.

## 1. What a trade rule does and does not do

A rule allocates between seller and buyer:
- where and when the seller delivers;
- when risk of loss or damage passes;
- who arranges and pays main carriage;
- who must insure (only two rules impose this);
- who clears export and who clears import;
- who loads and unloads at the named place;
- which documents and information each party provides.

A rule does not decide: transfer of ownership or title, price, payment method, remedies for breach, product conformity, or which law applies. These belong in the sales contract. A rule only applies if the contract incorporates it, stating rule + precise named place + edition, for example "FCA [warehouse street address, city, country], [edition]".

## 2. Any-mode rules

| Rule | Delivery and risk transfer | Main carriage paid by | Insurance duty | Export clearance | Import clearance and duties |
|---|---|---|---|---|---|
| EXW (Ex Works) | Goods placed at buyer's disposal at seller's premises, not loaded | Buyer | None | Buyer (seller assists) | Buyer |
| FCA (Free Carrier) | Handed to buyer's carrier at named place; seller loads if place is seller's premises, otherwise ready for unloading | Buyer | None | Seller | Buyer |
| CPT (Carriage Paid To) | Handed to first carrier at origin | Seller, to named destination | None | Seller | Buyer |
| CIP (Carriage and Insurance Paid To) | Handed to first carrier at origin | Seller, to named destination | Seller, higher minimum cover (all-risks type) | Seller | Buyer |
| DAP (Delivered at Place) | At named destination, on arriving vehicle, ready for unloading | Seller | None | Seller | Buyer |
| DPU (Delivered at Place Unloaded) | At named destination, unloaded | Seller | None | Seller | Buyer |
| DDP (Delivered Duty Paid) | At named destination, ready for unloading, import-cleared | Seller | None | Seller | Seller, including duties and taxes |

## 3. Sea and inland-waterway rules

| Rule | Delivery and risk transfer | Main carriage paid by | Insurance duty | Export clearance | Import clearance |
|---|---|---|---|---|---|
| FAS (Free Alongside Ship) | Alongside the vessel at named port of shipment | Buyer | None | Seller | Buyer |
| FOB (Free On Board) | On board the vessel at named port of shipment | Buyer | None | Seller | Buyer |
| CFR (Cost and Freight) | On board at port of shipment | Seller, to named destination port | None | Seller | Buyer |
| CIF (Cost, Insurance and Freight) | On board at port of shipment | Seller, to named destination port | Seller, basic minimum cover | Seller | Buyer |

These four fit bulk and break-bulk cargo loaded directly on a vessel. For containers handed over at an inland depot or terminal, the seller loses control before goods are on board but still holds risk; use FCA, CPT or CIP instead.

## 4. Reading the C-rules correctly

C-rules have two critical points: risk passes at origin (hand-over to the first carrier or on board), but the seller pays carriage to the named destination. A buyer under CIF bears the risk of loss at sea even though the seller booked and paid the voyage; that is why insurance cover and who holds the claim matter. Name both the delivery place (origin) and the destination where possible.

## 5. Selection guidance

| Situation | Suggested direction | Reason |
|---|---|---|
| Buyer has strong freight contracts and wants control | FCA (named origin) | Buyer controls carriage; seller handles export clearance |
| Seller cannot be expected to load or clear export but buyer cannot clear in seller's country | Avoid EXW; use FCA | EXW leaves export formalities with a buyer who may be unable to perform them |
| Seller has better freight rates, buyer wants simple delivered pricing | CPT/CIP or DAP | Choose CIP if insurance is needed and the higher minimum cover is wanted |
| Seller is to unload at destination (for example a project site) | DPU | Only rule where seller unloads at destination |
| Seller wants to offer fully landed price | DDP, only if seller can legally import and recover or absorb taxes | Seller bears import compliance in the buyer's country |
| Bulk commodities by ship | FOB, CFR, CIF, FAS | Vessel rail or alongside is the real hand-over |

Jurisdiction-specific; confirm locally: import registration, tax recovery, duty valuation basis (some countries value on a CIF-type basis, others on FOB-type), and export licensing.

## 6. Contract wording checks

- Rule, precise named place and edition are all present.
- Named place is specific enough to locate the hand-over point (address, terminal, berth).
- Loading and unloading costs at terminals are allocated where the rule leaves room (for example terminal handling charges).
- Insurance cover level, insured value and named beneficiary are stated when required or desired.
- Security-related information and pre-shipment requirements are assigned.
- Documents to be provided (transport document, on-board bill of lading under FCA when a letter of credit requires it, certificates of origin, packing lists) are listed.
- Title transfer, payment and remedies are covered elsewhere in the contract.
- Customs, dangerous goods and sanctions duties are assigned to a party able to perform them.

## 7. Responsibility map template

For each shipment leg record: party arranging, party paying, party bearing risk, insurer, document owner, customs filer and the evidence that the hand-over happened (signed receipt, on-board date, proof of delivery). Inconsistencies between this map and the insurance policy or customs plan should be resolved before shipment.
