import {
  EnvelopeIcon,
  GlobeAltIcon,
  MapPinIcon,
  PhoneIcon,
  TagIcon,
  UserIcon,
} from "@heroicons/react/20/solid";
import { TextLink } from "@zerpto/ui";
import type { Partner } from "../../api/types";
import { websiteHref } from "../../lib/format";
import { PartnerLogo } from "./partner-logo";

const MUTED = "text-zinc-600 dark:text-zinc-300";
const ICON = "size-4 shrink-0 text-zinc-400";

/** Under the name: logo, code, category and every way to reach them. */
export function ContactLine({ partner }: { partner: Partner }) {
  const { email, phone, website, category_name: category } = partner;
  const person = partner.contacts.find((contact) => contact.primary) ?? partner.contacts[0];
  const place = [partner.address?.district, partner.address?.province].filter(Boolean).join(", ");

  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm">
      <span className="flex items-center gap-2">
        <PartnerLogo name={partner.name} url={partner.logo_url} />
        <span className="font-mono text-xs text-zinc-500 dark:text-zinc-400">{partner.code}</span>
      </span>
      {category && (
        <span className={`flex items-center gap-1.5 ${MUTED}`}>
          <TagIcon aria-hidden="true" className={ICON} />
          {category}
        </span>
      )}
      {person && (
        <span className={`flex items-center gap-1.5 ${MUTED}`}>
          <UserIcon aria-hidden="true" className={ICON} />
          {person.name}
        </span>
      )}
      {email && (
        <span className="flex min-w-0 items-center gap-1.5">
          <EnvelopeIcon aria-hidden="true" className={ICON} />
          <TextLink href={`mailto:${email}`} className={`truncate ${MUTED}`}>
            {email}
          </TextLink>
        </span>
      )}
      {phone && (
        <span className="flex items-center gap-1.5">
          <PhoneIcon aria-hidden="true" className={ICON} />
          <TextLink href={`tel:${phone.replace(/\s+/g, "")}`} className={MUTED}>
            {phone}
          </TextLink>
        </span>
      )}
      {website && (
        <span className="flex min-w-0 items-center gap-1.5">
          <GlobeAltIcon aria-hidden="true" className={ICON} />
          <TextLink
            href={websiteHref(website)}
            target="_blank"
            rel="noreferrer"
            className={`truncate ${MUTED}`}
          >
            {website}
          </TextLink>
        </span>
      )}
      {place && (
        <span className={`flex items-center gap-1.5 ${MUTED}`}>
          <MapPinIcon aria-hidden="true" className={ICON} />
          {place}
        </span>
      )}
    </div>
  );
}
