# Freight and mode economics

Implementation detail for the `logistics-management` skill. All figures are illustrative and verified by calculation; replace with real tariffs, factors and data.

## 1. Chargeable weight

```text
Volumetric weight (kg) = length x width x height (cm) / divisor
Chargeable weight      = max(actual weight, volumetric weight)
```

Example: pallet 120 x 80 x 100 cm = 960,000 cubic cm. At divisor 6000, volumetric weight = 160 kg. Actual weight 95 kg, so chargeable weight = 160 kg; the shipper pays for 65 kg of air. Reducing height to 70 cm gives 112 kg volumetric, still above actual. Freshness: divisors (commonly 5000 or 6000 for air and express, different conventions for road and sea) vary by carrier and contract; last reviewed 2026-12.

## 2. Mode comparison on total cost

Shipment value 250,000; annual carrying rate 20 percent.

| Mode | Transit days | Freight | In-transit carrying cost | Total |
|---|---|---|---|---|
| Sea | 32 | 3,800 | 250,000 x 0.20 x 32 / 365 = 4,383.6 | 8,183.6 |
| Air | 6 | 21,000 | 250,000 x 0.20 x 6 / 365 = 821.9 | 21,821.9 |

Sea is cheaper by 13,638.3 per shipment before service effects. Add:
- **Safety stock for lead-time variability**: longer and more variable transit needs more safety stock at destination (see `inventory-management` for the formula).
- **Stock-out cost**: if the expected stock-out cost avoided by air exceeds the difference, air is justified for that shipment or SKU.
- **Hybrid**: base volume by sea, urgent top-ups by air.
- **Emissions**: air intensity per tonne-km is typically far higher than sea.

## 3. Landed cost

| Component | Amount |
|---|---|
| Goods price, FOB-type value | 250,000.0 |
| Ocean freight | 3,800.0 |
| Insurance premium (as quoted) | 761.4 |
| CIF-type value | 254,561.4 |
| Duty at 4 percent of CIF-type value (illustrative) | 10,182.5 |
| Brokerage, port handling and inland delivery | 1,200.0 |
| Landed cost | 265,943.9 |
| Units | 5,000 |
| Landed cost per unit | 53.19 |

Jurisdiction-specific; confirm locally: the duty rate, whether duty is assessed on a CIF-type or FOB-type value, and which import taxes are recoverable. Non-recoverable taxes belong in landed cost; recoverable ones do not.

## 4. Freight invoice audit

Check each invoice against:
- **Contract rate**: lane, mode, service level, weight break, minimum charge, validity date.
- **Weight and dimensions**: chargeable weight recomputed from shipment records; re-weigh disputes supported by evidence.
- **Fuel surcharge**: index and table as per contract for the shipment date.
- **Accessorials**: detention, demurrage, waiting time, liftgate, redelivery; each must be authorised and evidenced.
- **Duplicates**: same shipment billed twice or by two parties.
- **Proof of delivery**: service actually performed and on time if the rate assumes it.
- **Trade term**: charges that the contract assigns to the other party are rejected or recharged.

Track audit yield (overcharges recovered / invoice value) and root causes; feed recurring errors back into carrier reviews.

## 5. Carrier scorecard

| Measure | Weight | Target | Example result | Score (0-100) |
|---|---|---|---|---|
| On-time pickup | 15 | 98% | 96% | Linear between threshold 90% (0) and target (100) = 75 |
| On-time delivery | 35 | 95% | 92% | Threshold 85%: (92-85)/(95-85) x 100 = 70 |
| Damage and loss claims per 1,000 shipments | 20 | 1.0 | 1.5 | Threshold 3.0: (3.0-1.5)/(3.0-1.0) x 100 = 75 |
| Invoice accuracy | 15 | 99% | 97% | Threshold 95%: (97-95)/(99-95) x 100 = 50 |
| Responsiveness and data quality | 15 | Agreed rubric | Rubric 80 | 80 |

Composite = (15 x 75 + 35 x 70 + 20 x 75 + 15 x 50 + 15 x 80) / 100 = 70.25. Use written definitions (what counts as on time: agreed window, not carrier-promised date), a minimum sample size, and joint review of data with the carrier before allocating volume.

## 6. Transport emissions estimate

```text
Activity (tonne-km) = shipment mass (t) x distance (km)
Emissions (kg CO2e) = activity x emission intensity (kg CO2e per tonne-km)
```

Example: 12 t over 850 km = 10,200 tonne-km. With an illustrative road intensity of 0.08 kg CO2e per tonne-km, emissions = 816 kg CO2e. A full method should:
- cover every leg of the transport chain and hub operations (warehouses, terminals, transhipment);
- use actual distances and load factors where available, defaults otherwise, and state which;
- allocate shared vehicle emissions among shipments by a stated rule (mass, volume or pallet positions);
- state whether the scope is well-to-wheel (fuel production plus combustion) or tank-to-wheel;
- report data quality and assumptions.

Freshness: emission intensities depend on vehicle, fuel, load and the database used, and are updated regularly; the 0.08 value is illustrative only; last reviewed 2026-12.

## 7. Disruption playbook essentials

- Map critical lanes, single points of failure (one port, one carrier, one border crossing) and alternative routes with lead-time and cost.
- Set trigger points (for example vessel delay over a number of days) for switching modes or expediting.
- Keep pre-agreed contingency rates or capacity with secondary carriers.
- Agree in advance who may approve expedite, re-route or premium-freight spend and up to what amount; premium air or charter commitments above that limit need the budget owner's approval, and booked charters or cancelled bookings may carry non-refundable charges.
- Communicate revised dates to customers proactively with confidence levels.
- Record decisions and costs for post-event review.
