import { Badge, DocCard, Initials, TextLink } from "@zerpto/ui";
import type { PartnerContact } from "../../api/types";
import { useHost } from "../../host";
import { sortContacts } from "../../lib/entries";

const LINK = "block truncate text-zinc-600 dark:text-zinc-300";

/** The people to reach at the partner, the primary one first: one tile each, filling the row. */
export function ContactsCard({ contacts }: { contacts: PartnerContact[] }) {
  const t = useHost().t.detail;
  const ordered = sortContacts(contacts);

  return (
    <DocCard title={t.contacts}>
      {ordered.length === 0 && (
        <p className="py-2 text-sm text-zinc-500 dark:text-zinc-400">{t.noContacts}</p>
      )}
      <ul className="grid grid-cols-[repeat(auto-fit,minmax(15rem,1fr))] gap-3">
        {ordered.map((person) => (
          <li
            key={person.id}
            className="flex gap-3 rounded-lg p-3 ring-1 ring-zinc-200 dark:ring-white/10"
          >
            <Initials
              name={person.name}
              tone={person.primary ? "brand" : "neutral"}
              className="size-9 text-xs"
            />
            <div className="min-w-0 flex-1 text-sm">
              <p className="flex items-center gap-1.5 font-medium text-zinc-900 dark:text-white">
                <span className="truncate">{person.name}</span>
                {person.primary && <Badge tone="brand">{t.primary}</Badge>}
              </p>
              <p className="text-xs text-zinc-500 dark:text-zinc-400">
                {t.roles[person.role] ?? person.role}
              </p>
              <div className="mt-1.5 space-y-0.5 text-[13px]">
                {person.phone && (
                  <TextLink href={`tel:${person.phone.replace(/\s+/g, "")}`} className={LINK}>
                    {person.phone}
                  </TextLink>
                )}
                {person.email && (
                  <TextLink href={`mailto:${person.email}`} className={LINK}>
                    {person.email}
                  </TextLink>
                )}
              </div>
            </div>
          </li>
        ))}
      </ul>
    </DocCard>
  );
}
