import type { PhoneCountry } from "@zerpto/ui";
import type { Messages } from "../messages";

/** The country of a phone number nobody has picked one for. */
export const DEFAULT_PHONE_COUNTRY = "ID";

/** The longest calling code (`+1`, `+62`, `+971`, and a safe fourth digit). */
const MAX_DIAL_CODE_LENGTH = 4;

/** A phone number as the form holds it: the number as typed, and the picked country (ISO code). */
export type PhoneValue = {
  /**
   * The number as typed, without the country code. For a saved value nobody has changed it is the
   * stored string as is (E.164 or an old format), and `phoneCountry` is "".
   */
  phone: string;
  /** ISO code of the picked country, or "" when none was picked yet. */
  phoneCountry: string;
};

export const digitsOf = (value: string) => value.replace(/\D/g, "");

/** `+` and the calling code and the digits of `number`: `joinPhone("62", "812 3456")` is `+628123456`. */
export const joinPhone = (dialCode: string, number: string) =>
  `+${digitsOf(dialCode)}${digitsOf(number)}`;

/** The countries sharing a calling code, first alphabetically, or `preferred` when it is one. */
function pick(candidates: PhoneCountry[], preferred?: string): PhoneCountry {
  const wanted = preferred ? candidates.find((country) => country.code === preferred) : undefined;
  if (wanted) return wanted;
  return [...candidates].sort((a, b) => a.name.localeCompare(b.name, "en"))[0];
}

/**
 * Splits a `+…` value into its country and the rest, by the longest calling code that matches.
 * Several countries share some codes (`1`, `7`): `preferred` (an ISO code) wins when it has the
 * code, otherwise the first alphabetically. A value that cannot be matched (no leading `+`, an
 * unknown code, letters) comes back as `{ country: "", number: value }`, unchanged.
 */
export function splitPhone(
  value: string,
  countries: PhoneCountry[],
  preferred?: string,
): { country: string; number: string } {
  const unmatched = { country: "", number: value };
  const text = value.trim();
  if (!text.startsWith("+")) return unmatched;
  const rest = text.slice(1);
  if (/[^\d\s.()-]/.test(rest)) return unmatched;
  const digits = digitsOf(rest);
  for (let length = Math.min(MAX_DIAL_CODE_LENGTH, digits.length); length >= 1; length -= 1) {
    const dialCode = digits.slice(0, length);
    const candidates = countries.filter((country) => country.dialCode === dialCode);
    if (candidates.length > 0) {
      return { country: pick(candidates, preferred).code, number: digits.slice(length) };
    }
  }
  return unmatched;
}

/**
 * What a phone value shows in the field: the picked country and number, or, while none is picked,
 * the country of a saved `+…` value, or Indonesia (when the list has it).
 */
export function phoneParts(
  value: PhoneValue,
  countries: PhoneCountry[],
): { country: string; number: string } {
  if (value.phoneCountry) return { country: value.phoneCountry, number: value.phone };
  if (value.phone.trim().startsWith("+")) {
    const split = splitPhone(value.phone, countries);
    if (split.country) return split;
  }
  const fallback = countries.some((country) => country.code === DEFAULT_PHONE_COUNTRY)
    ? DEFAULT_PHONE_COUNTRY
    : "";
  return { country: fallback, number: value.phone };
}

/** The same number and country, so nothing was changed in the field. */
export const samePhone = (a: PhoneValue, b: PhoneValue) =>
  a.phone === b.phone && a.phoneCountry === b.phoneCountry;

/**
 * What is wrong with a typed number, in the user's language, or undefined. A blank number is not
 * a problem (it means no phone). Spaces, dots and dashes between digits are allowed and dropped.
 */
export function phoneError(
  country: string,
  number: string,
  countries: PhoneCountry[],
  t: Messages["validation"],
): string | undefined {
  if (!number.trim()) return undefined;
  const picked = countries.find((option) => option.code === country);
  if (!picked) return t.phoneCountryRequired;
  if (/[^\d\s.-]/.test(number)) return t.phoneDigitsOnly;
  const digits = digitsOf(number);
  if (digits.startsWith("0")) return t.phoneLeadingZero;
  const total = picked.dialCode.length + digits.length;
  if (total < 8 || total > 15) return t.phoneLength;
  return undefined;
}

/** The value the API takes: E.164, or `null` for no number (or no country to join it to). */
export function phoneToApi(value: PhoneValue, countries: PhoneCountry[]): string | null {
  const { country, number } = phoneParts(value, countries);
  if (!number.trim()) return null;
  const picked = countries.find((option) => option.code === country);
  return picked ? joinPhone(picked.dialCode, number) : null;
}
