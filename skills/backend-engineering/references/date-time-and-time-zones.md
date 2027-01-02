# Date, time and time zones

Platform-neutral rules for storing, computing and testing dates and times in services, with Java, .NET and Python examples. Time-zone rules change several times a year; keep the time-zone database current on every runtime, operating system and container image.

## 1. Choose the right kind of value

| Concept | Meaning | Typical types |
|---|---|---|
| Instant | A point on the global timeline | `Instant` (Java), `DateTimeOffset` in UTC (.NET), aware `datetime` in UTC (Python), `timestamptz` (PostgreSQL) |
| Offset date-time | An instant plus the UTC offset observed at that place and moment | `OffsetDateTime`, `DateTimeOffset` |
| Zoned date-time | A local date-time plus a time-zone identifier whose rules give the offset | `ZonedDateTime`, `DateTime` with `TimeZoneInfo`, `datetime` with `zoneinfo.ZoneInfo` |
| Local date-time | Wall-clock date and time without a zone; not an instant | `LocalDateTime`, `DateTime` with `Kind=Unspecified`, naive `datetime` |
| Date only, time only | Birthdays, business days, opening hours | `LocalDate`, `DateOnly`, `TimeOnly`, `date`, `time` |
| Duration versus period | Elapsed time versus calendar amounts ("1 day" is not always 24 hours) | `Duration`/`Period`, `TimeSpan`, `timedelta` |

- Record past events (logs, orders, audits) as instants in UTC.
- Record future events defined in local time (meetings, store openings, reminders at 09:00) as local date-time plus an IANA zone identifier, and compute the instant when needed. Rules for that zone may change before the event, so a precomputed UTC value or a fixed offset can become wrong.
- Keep date-only values as dates; converting a birthday to midnight UTC shifts it by a day for users west of UTC.

## 2. Zone identifiers

- Use IANA Time Zone Database identifiers (`Europe/London`, `America/New_York`, `Asia/Kolkata`). They encode each region's history of offsets and daylight-saving rules and are updated several times a year as governments change rules.
- Do not store abbreviations (`EST`, `IST`, `CST`): they are ambiguous and do not identify rules. Do not store fixed offsets (`+01:00`) in place of a zone for future local events.
- Windows has its own zone identifiers. .NET from version 6 accepts IANA identifiers on Windows (unless NLS or globalization invariant mode is enabled) and uses ICU data on Linux and macOS; `TimeZoneInfo.TryConvertIanaIdToWindowsId` and `TryConvertWindowsIdToIanaId` convert at boundaries. Store IANA identifiers and convert only where a Windows-specific API needs it.
- Keep the zone data current: the JDK's tzdata (updated with JDK updates or the TZUpdater tool), ICU or the OS package for .NET, the `tzdata` package or OS zoneinfo for Python (Windows has no system zoneinfo, so `zoneinfo` needs the `tzdata` package there), and the base image for containers. Check the data version in production when a rule change is announced.
- For text interchange of a timestamp with its zone, use RFC 3339 with the RFC 9557 suffix, for example `2027-03-28T09:00:00+02:00[Europe/Paris]`; otherwise send the instant plus the zone identifier in separate fields.

## 3. Daylight-saving gaps and overlaps

When clocks go forward, a range of local times does not exist (a gap). When clocks go back, a range of local times occurs twice (an overlap). Every conversion from local date-time to an instant must decide what to do in both cases.

| Case | Library default (check your version) | Decide explicitly |
|---|---|---|
| Gap | Java `ZonedDateTime.of` shifts the time forward by the gap length; Python `zoneinfo` accepts the nonexistent time and its offset depends on `fold`; .NET `TimeZoneInfo.IsInvalidTime` reports it and conversion throws | Move forward to the first valid instant (typical for reminders), or reject with a validation error for user input |
| Overlap | Java keeps the earlier offset unless a previous offset applies (`withEarlierOffsetAtOverlap`, `withLaterOffsetAtOverlap`); Python uses `fold=0` for the first occurrence and `fold=1` for the second; .NET `IsAmbiguousTime` and `GetAmbiguousTimeOffsets` | Choose earlier or later by business rule (for example the first occurrence for a daily job), and store the offset used |

- Recurring schedules ("every day at 02:30 local time") must state what happens on gap and overlap days: skip, move, or run once. Do not let the scheduler's default decide silently.
- Day arithmetic must use calendar periods in the zone (`plusDays`, `AddDays` on the local value then reconvert, `+ timedelta(days=1)` on a local value then localise) when "same time tomorrow" is meant; adding 24 hours is a different result across a transition.
- Reports grouped by local day must use the zone's day boundaries; local days can be 23 or 25 hours long.

## 4. Injected clocks and testable code

- Never call the system clock directly in domain logic. Inject a clock: `java.time.Clock`, `TimeProvider` (.NET 8 and later, with `FakeTimeProvider` in tests), or a callable or clock object in Python.
- Pass the time zone as data (the user's or the resource's zone), not the server's default zone. Servers and containers should run in UTC, but code must not depend on that.
- Use monotonic clocks for measuring elapsed time and timeouts (`System.nanoTime`, `Stopwatch`, `time.monotonic`); wall-clock time can jump.
- Format for display only at the edge, in the viewer's locale and zone.

```java
// Java: next run of a daily local-time job, explicit on gaps and overlaps
ZonedDateTime nextRun(Clock clock, ZoneId zone, LocalTime at) {
    ZonedDateTime now = ZonedDateTime.now(clock.withZone(zone));
    LocalDate day = now.toLocalTime().isBefore(at) ? now.toLocalDate() : now.toLocalDate().plusDays(1);
    ZonedDateTime candidate = ZonedDateTime.of(day, at, zone)   // gap: shifted forward
                                           .withEarlierOffsetAtOverlap(); // overlap: first occurrence
    return candidate;
}
```

```python
# Python: detect nonexistent and ambiguous local times with zoneinfo
from datetime import datetime, timezone
from zoneinfo import ZoneInfo

def classify(local: datetime, zone: str) -> str:
    tz = ZoneInfo(zone)
    first, second = local.replace(tzinfo=tz, fold=0), local.replace(tzinfo=tz, fold=1)
    if first.utcoffset() == second.utcoffset():
        return "normal"
    round_trip = first.astimezone(timezone.utc).astimezone(tz).replace(tzinfo=None)
    return "ambiguous" if round_trip == local else "nonexistent"
```

```csharp
// .NET: injected TimeProvider and explicit invalid/ambiguous checks
public DateTimeOffset ToInstant(DateTime local, TimeZoneInfo zone)
{
    if (zone.IsInvalidTime(local)) throw new ArgumentException("Local time does not exist in this zone.");
    var offset = zone.IsAmbiguousTime(local)
        ? zone.GetAmbiguousTimeOffsets(local).Max() // earlier instant: the pre-transition (larger) offset in zones that advance clocks
        : zone.GetUtcOffset(local);
    return new DateTimeOffset(DateTime.SpecifyKind(local, DateTimeKind.Unspecified), offset);
}
```

## 5. Storage and interchange

- Databases: store instants in a type that normalises to UTC (`timestamptz` in PostgreSQL, `datetimeoffset` or UTC `datetime2` in SQL Server); store zone identifiers as text beside future local events.
- APIs: send instants as RFC 3339 strings with `Z` or an offset; never send local date-times without stating the zone. Document which fields are dates, instants or local times.
- Logs and traces: UTC with an explicit offset.
- Queues and schedulers: store the rule (local time plus zone plus gap and overlap policy), not a list of precomputed UTC instants far into the future.

## 6. Test cases for DST transitions

Run these with an injected clock and with the zone data version pinned in the test environment:

| Test | Example (Europe/London) | Expect |
|---|---|---|
| Local time inside a gap | 2027-03-28 01:30 | Handled by the stated policy (shifted to 02:30 BST or rejected) |
| Local time inside an overlap | 2027-10-31 01:30 | Earlier or later occurrence per the stated policy; offset recorded |
| Daily job across spring-forward | 01:30 daily from 27 to 29 March | Runs once each day per policy; no crash or double run |
| Daily job across fall-back | 01:30 daily from 30 October to 1 November | Runs exactly once on the overlap day |
| "Tomorrow same time" across a transition | 12:00 on the day before | 12:00 local next day, which is 23 or 25 hours later |
| Local-day report | Transition day | 23 or 25 hours of data grouped into that day |
| Southern hemisphere and non-hour offsets | `Australia/Sydney`, `Asia/Kolkata` (+05:30), `Asia/Kathmandu` (+05:45) | Correct offsets; no assumption of whole hours or northern summer |
| Rule change | A zone whose rules differ between two tzdata versions | Future events recomputed from local time plus zone, not stale UTC |
| Server zone independence | Run the suite with the process zone set to a non-UTC zone | Same results |

Confirm transition dates for the test year from the time-zone database rather than hard-coding assumptions.

## 7. Review checklist

- [ ] Each timestamp field is classified as instant, local date-time with zone, or date-only.
- [ ] IANA identifiers stored; no abbreviations or fixed offsets for future local events.
- [ ] Gap and overlap policies stated and implemented for every local-to-instant conversion and recurring schedule.
- [ ] Clock injected; no direct system-clock calls in domain logic; monotonic clock for durations.
- [ ] DST transition tests present and passing with a non-UTC process zone.
- [ ] Time-zone data update path known for every runtime and image.
