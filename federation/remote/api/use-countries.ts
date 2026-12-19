import type { PhoneCountry } from "@zerpto/ui";
import { DEFAULT_PHONE_COUNTRY } from "../lib/phone";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** One empty list, so a component depending on `countries` does not see a new one each render. */
const NONE: PhoneCountry[] = [];

/**
 * The countries with a calling code, for the phone picker: Indonesia first, the rest in the order
 * the API gives them. Countries without a calling code are left out. Call it once per form and
 * pass the list down, so the form and every contact row share one request. While it loads, or when
 * it fails, `countries` is empty: the picker is off but the number can still be typed.
 */
export function useCountries(enabled = true) {
  const client = useClient();
  const query = useRemote<PhoneCountry[]>(
    async (signal) => {
      const result = await client.countries(signal);
      if (!result.ok) return result;
      const countries: PhoneCountry[] = [];
      for (const region of result.data) {
        if (region.calling_code) {
          countries.push({ code: region.code, name: region.name, dialCode: region.calling_code });
        }
      }
      const home = countries.filter((country) => country.code === DEFAULT_PHONE_COUNTRY);
      const rest = countries.filter((country) => country.code !== DEFAULT_PHONE_COUNTRY);
      return { ok: true, data: [...home, ...rest] };
    },
    "countries",
    enabled,
  );
  return { countries: query.data ?? NONE, isPending: query.isPending, failed: query.isError };
}
