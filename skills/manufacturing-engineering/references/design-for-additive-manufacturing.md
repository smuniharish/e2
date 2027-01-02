# Design for additive manufacturing

Load this reference when designing, reviewing or preparing parts for 3D printing: material extrusion (FDM/FFF), vat photopolymerisation (SLA/DLP), and powder-bed fusion of polymers (SLS/MJF). It covers clearances, holes and fasteners, orientation, mesh checks and safe handover to a printer. Process selection across manufacturing methods is in [capability-pfmea-fai.md](capability-pfmea-fai.md) section 8; strength, fatigue and tolerance analysis in `mechanical-engineering`. All dimensional values here are starting points: every printer, material and slicer profile differs, so confirm with test coupons before relying on a fit.

## 1. Process comparison for design decisions

| Property | FDM/FFF | SLA/DLP | SLS/MJF |
| --- | --- | --- | --- |
| Typical starting clearance between mating printed parts | 0.2 to 0.5 mm | 0.1 to 0.2 mm | 0.2 to 0.4 mm |
| Supports | Needed beyond about 45 degrees overhang; leave marks | Needed; leave witness marks; affect orientation | Not needed (powder supports); trapped powder must escape |
| Anisotropy | Strong: weakest across layers (Z) | Low to moderate | Low to moderate |
| Small holes | Print undersized | Close to nominal after cure | Close to nominal; may need powder removal |
| Post-processing | Support removal, optional sanding or annealing | Washing and UV post-cure (strength and dimensions change) | Depowdering, bead blasting, optional dyeing |

## 2. Test coupons before fits

Print a calibration coupon in the same material, printer, nozzle or resin, layer height and orientation as the real part, containing:

- a set of pins in holes at stepped clearances (for example 0.1 mm steps) to find the slip, sliding and press fits;
- holes of the nominal sizes used in the design, to measure shrinkage or undersize;
- any snap-fit, thread or insert feature planned.

Record the measured results against the profile name. Re-run after changing material batch, nozzle, printer or profile.

## 3. Holes, fasteners and inserts

- **FDM holes print undersized**, especially small vertical holes, because the polygonal path and extrusion width pull inward. Either compensate in the model from coupon results, or print slightly small and drill or ream to size when accuracy matters.
- **Clearance holes** for screws: start from the standard clearance series (ISO 273 fine, medium and coarse: for example M3 3.2, 3.4 or 3.6 mm; M4 4.3, 4.5 or 4.8 mm; M5 5.3, 5.5 or 5.8 mm) and add the printer's measured undersize.
- **Tapping into plastic**: usable for low loads and few assembly cycles. Common metric tap drill sizes are M3 2.5 mm, M4 3.3 mm, M5 4.2 mm and M6 5.0 mm; thread-forming screws designed for plastics are often better.
- **Heat-set inserts** give durable metal threads. Size the hole from the insert maker's data sheet for the specific insert and material, leave wall thickness around the insert, and install with a controlled temperature tool.
- **Captive nuts**: hexagonal pockets sized from coupon tests, with a bridge layer or a pause-and-insert step.
- **Printed threads**: generally practical only for larger sizes (about M8 and up) or coarse custom threads; model them with extra clearance.
- **Horizontal holes in FDM**: use a teardrop or diamond top to avoid drooping unsupported roofs.

## 4. Orientation and geometry rules (FDM)

- Orient so the main load runs along the layers, not across them; layer bonds are the weak direction. A hook or clip printed standing up can snap along a layer line at a fraction of the in-plane strength.
- Keep overhangs within about 45 degrees from vertical, or add chamfers instead of fillets on downward-facing edges.
- Bridges (unsupported horizontal spans between two supports) are usually acceptable for short spans; test longer ones.
- **Elephant's foot**: the first layers spread outward. Add a small chamfer (for example 0.3 to 0.5 mm) on bottom edges that must fit or look clean.
- Minimum wall: at least two extrusion widths; use whole multiples of the extrusion width for thin walls.
- Put cosmetic faces away from supports and seams.
- For SLA, avoid large flat areas parallel to the build plate (suction forces) and add drain holes to hollow parts; for SLS and MJF, add escape holes so unsintered powder can be removed.

## 5. Mesh checks before slicing

| Check | Why | Pass condition |
| --- | --- | --- |
| Closed and manifold | Open or non-manifold edges make the slicer guess the inside | No boundary or non-manifold edges |
| Consistent normals | Inverted faces create holes or missing walls | All normals point outward |
| Single shell or intended multiple bodies | Overlapping bodies cause thin internal walls | Shells intended; overlaps merged |
| Units and scale | Inch and millimetre confusion is common in STL | Bounding box matches the intended dimensions |
| Minimum features | Features below nozzle or laser resolution vanish | Smallest wall and hole above the process minimum |
| Export resolution | Coarse tessellation makes faceted holes and curves | Chord tolerance fine enough for functional features |

## 6. Safe handover to the printer

Printers execute machine code that moves heaters and motors; treat the handover as a safety boundary.

- Generate G-code with the slicer from a reviewed profile. Do not hand-write or edit G-code for a job except under a controlled, reviewed procedure.
- Do not run unreviewed post-processing scripts from shared or downloaded slicer profiles; they can inject arbitrary commands.
- Before printing, check the generated file: homing before moves, waiting for temperature before extrusion, temperatures within the material and printer limits, heaters and motors switched off at the end, and no commands that change firmware settings or save configuration.
- A person who can see the printer starts the print, watches the first layers and stays within reach or uses monitoring with automatic shutdown. Agents and automated workflows prepare files; they do not start unattended prints.
- Follow the printer maker's guidance on ventilation and fume or particle extraction for the material, and on resin handling and personal protective equipment for SLA.

## 7. Failure modes

- Fits designed from another printer's clearances, failing in assembly.
- Load-bearing features printed with the load across layers.
- Holes that need drilling because undersize was not compensated.
- Inserts installed in holes sized by guesswork, spinning out or cracking bosses.
- Meshes with unit or normal errors that slice into the wrong size or with missing walls.
- G-code from unreviewed profiles or scripts reaching a printer that then runs unattended.
