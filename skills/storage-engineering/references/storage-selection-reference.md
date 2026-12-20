# Storage selection and protection reference

Freshness: verify against current provider documentation; last reviewed 2026-12. Service names, limits and storage-class rules change.

## 1. Provider service mapping

| Class | AWS | Azure | Google Cloud | Self-managed |
|---|---|---|---|---|
| Block | EBS (gp3, io2), instance store | Managed Disks (Premium SSD v2, Ultra, Standard SSD) | Persistent Disk, Hyperdisk, Local SSD | SAN LUNs, Ceph RBD |
| File (NFS/SMB) | EFS, FSx (Windows, ONTAP, OpenZFS, Lustre) | Azure Files, Azure NetApp Files | Filestore | NFS servers, CephFS |
| Object | S3 | Blob Storage (ADLS Gen2 with hierarchical namespace) | Cloud Storage | MinIO-compatible, Ceph RGW |
| Archive | S3 Glacier classes | Blob archive tier | Archive storage class | Tape libraries |

Key differences to check per service: zone vs region scope, maximum IOPS and throughput per volume and per instance, minimum billable duration per class, retrieval latency and cost for archive, protocol versions supported.

## 2. Sizing worksheet

| Item | Value | Source |
|---|---|---|
| Peak read IOPS / write IOPS | | metrics at p99 of 1-minute windows over peak week |
| Dominant I/O size | | `iostat` average request size or database page size |
| Peak throughput MB/s | | metrics |
| Concurrency (outstanding I/O) | | `iostat` aqu-sz, application thread or connection pool size |
| Latency target p99 | | SLO |
| Current capacity and monthly growth | | capacity metrics |
| Growth horizon (months) | | planning period plus procurement lead time |
| Headroom | 20-40 percent | policy |
| Instance or node bandwidth limit | | provider instance specification |

Check order: application concurrency -> volume IOPS/throughput -> instance storage bandwidth -> account or region quota. The lowest limit wins.

## 3. Snapshot and backup consistency procedures

### Crash-consistent block snapshot
Acceptable for filesystems with journaling when the application recovers like after power loss. Multi-volume applications require multi-volume crash-consistent snapshot groups taken at the same instant.

### Application-consistent snapshot (Linux filesystem)
1. Ask the application to flush or enter backup mode (database-specific).
2. `fsfreeze --freeze /mnt/data`
3. Trigger the snapshot (provider API); keep the freeze window to seconds.
4. `fsfreeze --unfreeze /mnt/data`
5. Record the snapshot ID, time and application state marker.

Always unfreeze in a `finally`-style handler; a frozen filesystem blocks writes and can stall the service.

### Databases
Prefer native mechanisms: base backup plus continuous log archiving for point-in-time recovery (for example PostgreSQL base backups with WAL archiving) or managed-service automated backups with PITR. Storage snapshots of a running database without coordination may not be restorable.

## 4. Immutability and retention options

| Need | AWS | Azure | Notes |
|---|---|---|---|
| Prevent deletion for fixed period, admins can override with special permission | S3 Object Lock governance mode | Immutable blob storage time-based policy (unlocked) | Good for operational protection |
| Regulatory WORM, nobody can shorten or delete | S3 Object Lock compliance mode | Locked time-based retention policy | Irreversible; test on non-production first |
| Indefinite hold for litigation | S3 Object Lock legal hold | Legal hold on container | Remove only through legal process |
| Backup vault immutability | AWS Backup Vault Lock | Azure Backup immutable vault | Separate account/subscription and credentials |

Retention design rules:
- Retention minimum comes from legal, regulatory and RPO needs; maximum comes from privacy and data-minimisation obligations. Both must be honoured.
- Deletion requests (for example personal data erasure) conflict with WORM; document the legal basis that prevails and isolate personal data where possible.

## 5. Encryption at rest

| Option | Control | Operational cost |
|---|---|---|
| Provider-managed keys | Provider manages and rotates | Lowest; meets most baseline requirements |
| Customer-managed keys in cloud KMS | You control policy, rotation, disablement | Key policy reviews; outage if key disabled |
| Customer-provided or external keys (HSM, hold-your-own-key) | Maximum control | Highest; availability depends on your key service |
| Client-side encryption | Provider never sees plaintext | Breaks server-side features (search, analytics), key distribution burden |

Envelope encryption: data keys encrypt data; a key-encryption key in KMS encrypts data keys. Rotating the KEK does not require re-encrypting all data.

## 6. Object store design rules
- Keys: avoid sequential hot prefixes for very high request rates where the service partitions by prefix; include a hash or distribute across prefixes if limits apply.
- Object size: aggregate small records into larger objects (for example 64-512 MB analytics files) to reduce request cost and listing overhead.
- Multipart uploads for large objects; lifecycle rule to abort incomplete uploads.
- Use conditional writes or object versioning when multiple writers may update the same key.
- Do not rely on listing for correctness of pipelines; maintain a manifest or table format.

## 7. Troubleshooting commands (Linux)

| Symptom | Command | Look for |
|---|---|---|
| Slow I/O | `iostat -x 1` | r_await/w_await rising, aqu-sz high, %util near 100 on non-parallel devices |
| Which process | `pidstat -d 1`, `iotop` | Top readers/writers |
| Full disk | `df -h`, `du -xh --max-depth=1 /path` | Unexpected large directories |
| Out of inodes | `df -i` | IUse% at 100 with free space remaining |
| Device errors | `dmesg -T`, `journalctl -k` | I/O errors, resets, timeouts |
| Mount options | `findmnt -o TARGET,SOURCE,FSTYPE,OPTIONS` | Missing noatime, unexpected sync options |
| NFS client stats | `nfsiostat` | Retransmits, high RTT |

## 8. Restore drill template
1. Choose the recovery point and target location (never overwrite production during a drill).
2. Start a timer; restore; record elapsed time per phase (retrieve, rehydrate, attach, application recovery).
3. Validate integrity: checksums against manifest, row counts, application smoke tests.
4. Record data age at recovery point versus the RPO.
5. Clean up restored copies and record findings and fixes.
