// DESIGN-CLOCK-01. Called after structural decoding, including on nested values.
import type { ClockReading, ClockRecoveryEvidence, ClockCheckpoint } from './schema.js';

function recovery(v: ClockRecoveryEvidence): string | undefined {
  if (v.checkpoint.object_type !== 'echo.clock-checkpoint') return 'wrong checkpoint type';
  const a = v.start.reading;
  const b = v.end.reading;
  if (!a || !b || v.start.role !== 4 || v.end.role !== 4) return 'missing recovery sample';
  if (v.method === 2) {
    const m = v.mapping;
    if (!m) return 'missing epoch mapping';
    return checkDelta(v, m.end_lower_ns - m.start_upper_ns, m.end_upper_ns - m.start_lower_ns);
  }
  const s = a.source;
  const t = b.source;
  if (
    a.scale !== 1 ||
    b.scale !== 1 ||
    !a.boot_id ||
    a.boot_id !== b.boot_id ||
    a.epoch !== b.epoch ||
    s.object_type !== t.object_type ||
    s.resource_version !== t.resource_version ||
    s.byte_length !== t.byte_length ||
    !s.digest.every((x, i) => x === t.digest[i])
  )
    return 'incomparable monotonic samples';
  if (
    a.lower_ns === undefined ||
    a.upper_ns === undefined ||
    b.lower_ns === undefined ||
    b.upper_ns === undefined
  )
    return 'incomplete direct samples';
  return checkDelta(v, b.lower_ns - a.upper_ns, b.upper_ns - a.lower_ns);
}

function checkDelta(v: ClockRecoveryEvidence, low: bigint, high: bigint): string | undefined {
  if (v.elapsed.lower_ns < low || v.elapsed.upper_ns > high)
    return 'elapsed bounds outside endpoint evidence';
}

export function clockError(name: string, v: Record<string, unknown>): string | undefined {
  let lo: bigint | undefined;
  let hi: bigint | undefined;
  switch (name) {
    case 'ClockReading': {
      const r = v as unknown as ClockReading;
      [lo, hi] =
        r.scale === 2 ? [r.lower_calendar_ns, r.upper_calendar_ns] : [r.lower_ns, r.upper_ns];
      if (lo === undefined && hi === undefined) return 'missing clock bounds';
      break;
    }
    case 'ClockElapsedRange':
    case 'ClockGapBound':
      lo = v.lower_ns as bigint | undefined;
      hi = v.upper_ns as bigint | undefined;
      if (typeof v.nominal_ns === 'bigint' && (v.nominal_ns < lo! || v.nominal_ns > hi!))
        return 'nominal outside elapsed bounds';
      break;
    case 'ClockMappedEndpoints':
      if ((v.start_lower_ns as bigint) > (v.start_upper_ns as bigint))
        return 'reversed mapped start bounds';
      lo = v.end_lower_ns as bigint;
      hi = v.end_upper_ns as bigint;
      break;
    case 'ClockCoverage':
      lo = v.start_ns as bigint;
      hi = v.end_ns as bigint;
      break;
    case 'ClockGapTerm':
      return v.coefficient === 0n ? 'empty gap term' : undefined;
    case 'ClockCheckpoint':
      return (v as unknown as ClockCheckpoint).anchor_sample.role === 4
        ? undefined
        : 'wrong anchor role';
    case 'ClockRecoveryEvidence':
      return recovery(v as unknown as ClockRecoveryEvidence);
  }
  return lo !== undefined && hi !== undefined && lo > hi ? 'reversed time bounds' : undefined;
}
