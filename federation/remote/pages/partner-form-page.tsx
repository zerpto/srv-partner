import { PageContainer, QueryError, Section } from "@zerpto/ui";
import type { PartnerKind } from "../api/types";
import { usePartner } from "../api/use-partner";
import { PartnerForm } from "../components/partners/partner-form";
import { useHost } from "../host";
import { partnerAccess } from "../permissions";

/** `/partner/{kind}/new` (no id) or `/partner/{kind}/{id}/edit`: create or edit one record. */
export function PartnerFormPage({ kind, id }: { kind: PartnerKind; id?: string }) {
  const { permissions } = useHost();
  const { manage, read } = partnerAccess(permissions, kind);
  const existing = usePartner(kind, read ? id : undefined);

  // Both need `manage` (the API checks); `read` alone opens the view page.
  if (!read || !manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (id && existing.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (id && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return <PartnerForm key={id ?? "new"} kind={kind} partner={existing.data} />;
}
