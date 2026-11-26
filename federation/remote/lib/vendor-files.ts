import type { ExtensionLocale } from "@zerpto/ui/extension";
import type { VendorAttachment, VendorFileKind } from "../api/types";

/** The kinds of file a vendor keeps, in the order the shelf offers them. */
export const FILE_KINDS: VendorFileKind[] = [
  "tax_registration",
  "business_license",
  "bank_letter",
  "contract",
  "price_list",
  "other",
];

/** How much each kind is wanted. Only a hint on the shelf: the API requires none of them. */
export const FILE_NEED: Record<VendorFileKind, "required" | "recommended" | "optional"> = {
  tax_registration: "required",
  business_license: "recommended",
  bank_letter: "recommended",
  contract: "optional",
  price_list: "optional",
  other: "optional",
};

/** What the partner API takes for a vendor file: PDF, JPEG or PNG, up to 10 MB each, 10 a call. */
export const FILE_TYPES = ["application/pdf", "image/jpeg", "image/png"];
export const MAX_FILE_BYTES = 10 * 1024 * 1024;
export const MAX_FILES_PER_CALL = 10;

/** What the API takes for a logo: PNG, JPEG or WebP, up to 2 MB. */
export const LOGO_TYPES = ["image/png", "image/jpeg", "image/webp"];
export const MAX_LOGO_BYTES = 2 * 1024 * 1024;

export function isFileKind(kind: string): kind is VendorFileKind {
  return (FILE_KINDS as string[]).includes(kind);
}

/** A file size for the shelf: "12 KB", "1.4 MB". */
export function formatSize(bytes: number, locale: ExtensionLocale) {
  const megabytes = bytes >= 1024 * 1024;
  return new Intl.NumberFormat(locale === "id" ? "id-ID" : "en-GB", {
    style: "unit",
    unit: megabytes ? "megabyte" : "kilobyte",
    maximumFractionDigits: megabytes ? 1 : 0,
  }).format(megabytes ? bytes / (1024 * 1024) : Math.max(1, Math.round(bytes / 1024)));
}

/** A saved file as the shelf's `EditableAttachment`. */
export const savedFile = (file: VendorAttachment) => ({
  id: file.id,
  kind: file.kind as string,
  name: file.filename,
  size: file.size,
  mime: file.content_type,
  // Null while the file service is down: the cover stays blank.
  url: file.download_url ?? "",
  by: "—",
  at: file.created_at.slice(0, 10),
  local: false,
});
