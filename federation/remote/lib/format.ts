import type { ExtensionLocale } from "@zerpto/ui/extension";

const NUMBER_LOCALES: Record<ExtensionLocale, string> = { en: "en-GB", id: "id-ID" };

/**
 * A decimal string with the language's separators, never through a float. A zero fraction is left
 * out. Anything that is not a plain decimal is returned as it came.
 */
export function formatAmount(value: string, locale: ExtensionLocale): string {
  const match = /^(\d+)(?:\.(\d+))?$/.exec(value);
  if (!match) return value;
  const format = new Intl.NumberFormat(NUMBER_LOCALES[locale]);
  const point = format.formatToParts(1.5).find((part) => part.type === "decimal")?.value ?? ".";
  const [, whole, fraction] = match;
  const tail = fraction && /[1-9]/.test(fraction) ? `${point}${fraction}` : "";
  return `${format.format(BigInt(whole))}${tail}`;
}

/** The country of an ISO 3166-1 alpha-2 code in the user's language; the code if unknown. */
export function countryName(code: string, locale: ExtensionLocale): string {
  try {
    return new Intl.DisplayNames([locale], { type: "region" }).of(code) ?? code;
  } catch {
    return code;
  }
}

/** A website as typed (`example.com`) as a link; always `http` or `https`. */
export function websiteHref(website: string): string {
  return /^https?:\/\//i.test(website) ? website : `https://${website}`;
}

/**
 * A decimal string as money in `currency`, never through a float. A zero fraction is left out.
 * Without a currency, or for anything that is not a plain decimal, as `formatAmount`.
 */
export function formatMoney(value: string, currency: string | undefined, locale: ExtensionLocale) {
  const match = /^(\d+)(?:\.(\d+))?$/.exec(value);
  if (!match || !currency || !/^[A-Z]{3}$/.test(currency)) return formatAmount(value, locale);
  const [, whole, fraction] = match;
  const format = new Intl.NumberFormat(NUMBER_LOCALES[locale], {
    style: "currency",
    currency,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  });
  const parts = format.formatToParts(BigInt(whole));
  if (fraction && /[1-9]/.test(fraction)) {
    const decimals = new Intl.NumberFormat(NUMBER_LOCALES[locale]).formatToParts(1.5);
    const point = decimals.find((part) => part.type === "decimal")?.value ?? ".";
    const last = parts.map((part) => part.type).lastIndexOf("integer");
    parts[last] = {
      ...parts[last],
      value: `${parts[last].value}${point}${fraction.padEnd(2, "0")}`,
    };
  }
  return parts.map((part) => part.value).join("");
}
