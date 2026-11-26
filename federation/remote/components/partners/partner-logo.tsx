import { Initials } from "@zerpto/ui";
import { useState } from "react";

/** The partner's logo, or its initials without one (or when the short-lived link has expired). */
export function PartnerLogo({ name, url }: { name: string; url?: string | null }) {
  const [failed, setFailed] = useState<string | null>(null);
  if (!url || failed === url) {
    return <Initials name={name} tone="brand" className="size-7 text-[11px]" />;
  }
  return (
    <img
      src={url}
      alt=""
      onError={() => setFailed(url)}
      className="size-7 shrink-0 rounded-full bg-white object-contain ring-1 ring-zinc-200 dark:ring-white/10"
    />
  );
}
