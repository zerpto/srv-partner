/** How far an order's lines have moved, computed from decimal strings without floats. */

const DECIMAL = /^(\d+)(?:\.(\d{1,6}))?$/;

/** A non-negative decimal string in millionths; `null` for anything else. */
function millionths(value: unknown): bigint | null {
  const match = typeof value === "string" ? DECIMAL.exec(value) : null;
  return match ? BigInt(match[1]) * 1_000_000n + BigInt((match[2] ?? "").padEnd(6, "0")) : null;
}

/**
 * The share (0 to 1) of an order already received or delivered, by value (by quantity when no line
 * has a price). More than ordered on one line never makes up for less on another, and it is 1 only
 * when every line is complete. `null` when there are no lines or a quantity is missing.
 */
export function progressShare(
  lines: { quantity: unknown; unit_price: unknown; done: unknown }[],
): number | null {
  let value = 0n;
  let valueDone = 0n;
  let quantity = 0n;
  let quantityDone = 0n;
  let open = false;
  for (const line of lines) {
    const ordered = millionths(line.quantity);
    const done = millionths(line.done);
    if (ordered === null || done === null) return null;
    const counted = done > ordered ? ordered : done;
    const price = millionths(line.unit_price) ?? 0n;
    if (counted < ordered) open = true;
    value += ordered * price;
    valueDone += counted * price;
    quantity += ordered;
    quantityDone += counted;
  }
  if (quantity === 0n) return null;
  if (!open) return 1;
  const [part, whole] = value > 0n ? [valueDone, value] : [quantityDone, quantity];
  return Math.min(Number((part * 10_000n) / whole) / 10_000, 0.99);
}
