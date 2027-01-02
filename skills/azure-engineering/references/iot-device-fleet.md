# IoT device fleets on Azure

Use for connected-device solutions (sensors, gateways, building and city infrastructure, industrial equipment) built on Azure IoT services. Service names and limits change; confirm current capabilities, quotas and regions in the product documentation before design sign-off.

## 1. Provisioning and device identity
- Give every device its own identity; never share credentials across a fleet.
- Use zero-touch provisioning through the Device Provisioning Service: devices are enrolled individually or in groups, present their credential at first boot, and are assigned to an IoT hub by an allocation policy (for example lowest latency, evenly weighted, or custom logic). Reprovisioning moves a device between hubs when ownership or location changes.
- Prefer X.509 certificates chained to a certificate authority you control, with the private key kept in a hardware security module or TPM where the hardware allows. Symmetric keys are simpler but must be derived per device from a group key and stored securely.
- Credential rotation: for certificates, issue new leaf certificates before expiry and update the enrolment's CA chain in overlap; for symmetric keys, roll between primary and secondary keys so devices keep working during the change. Revoke by disabling the individual enrolment or device identity, and blocking compromised certificates.
- Keep an inventory that ties device identity to hardware serial, owner, location, firmware version and credential expiry, and alert before expiries.

## 2. Telemetry ingestion, buffering and offline behaviour
- Separate device-to-cloud telemetry, cloud-to-device commands and desired or reported configuration state (device twins); route telemetry to the store or stream each consumer needs rather than one sink for all.
- Size hub units and partitions for peak message rates, including the burst when many devices reconnect after an outage.
- At the edge, buffer messages locally when the cloud is unreachable (store and forward) with a time-to-live and disk limit; on reconnect, messages are sent in order. Decide what happens when the buffer fills: drop oldest, drop lowest priority, or summarise.
- Design for duplicates and late arrivals: include a device timestamp and sequence number, make downstream processing idempotent, and window by event time.

| Failure mode | Symptom | Mitigation |
|---|---|---|
| Device offline | Gaps in telemetry; the cloud side may still show a healthy connection status for a while | Heartbeat with a missed-heartbeat alert; do not rely on connection status alone |
| Buffer overflow at edge | Oldest data lost after long outage | Size disk for the longest expected outage; summarise or prioritise; alert on buffer usage |
| Reconnect storm | Throttling, dropped messages | Randomised back-off with jitter on devices; capacity for burst |
| Clock drift | Out-of-order or wrongly windowed data | Time synchronisation; record both device and ingestion timestamps |
| Poison messages | Processing stalls | Dead-letter route and alert |

## 3. Over-the-air updates
- **Should:** Verify the signature of every update package on the device against a trusted key before installing, and reject unsigned or mismatched packages.
- Choose package-based updates (individual components) or image-based updates (whole file system); image-based updates with A/B partitions let the device boot the new image and fall back to the previous one if health checks fail.
- Roll out in staged rings: lab devices, a small canary group in production, then progressively larger groups defined by device group tags. Advance only when success rate, health telemetry and error logs for the current ring meet stated criteria; halt automatically on breach.
- Rollback: keep the previous image or package available; define the health checks that trigger automatic fallback; record which version each device runs.
- Record the manifest (version, compatibility, hashes, signer) and the result per device for audit.

## 4. Edge or cloud processing
| Process at the edge when | Process in the cloud when |
|---|---|
| Actions need low latency or must continue offline (safety interlocks, local control) | Analysis needs data from many devices or long history |
| Bandwidth or data costs are high and data can be filtered or aggregated locally | Models or rules change often and central deployment is simpler |
| Privacy or data-residency rules favour keeping raw data local (for example video) | Devices lack compute, power or secure storage for the workload |
| Intermittent connectivity is expected | Central audit, governance and cross-fleet correlation are required |

Split the workload where both apply: filter, aggregate and act locally; send summaries and exceptions to the cloud; keep the edge modules under the same deployment, update and monitoring process as the devices. For firmware update architecture principles independent of Azure, see `embedded-systems` or the relevant device skill.
