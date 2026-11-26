import { MagnifyingGlassIcon } from "@heroicons/react/24/outline";
import { EmptyState, PageContainer, QueryError, Section, TextLink } from "@zerpto/ui";
import type { PartnerKind } from "../api/types";
import { usePartner } from "../api/use-partner";
import { PartnerView } from "../components/partners/partner-view";
import { useHost } from "../host";
import { partnerAccess } from "../permissions";
import { paths } from "../router";

/** `/partner/{kind}/{id}`: one customer or vendor. */
export function PartnerViewPage({ kind, id }: { kind: PartnerKind; id: string }) {
  const { t: messages, permissions } = useHost();
  const { read } = partnerAccess(permissions, kind);
  const existing = usePartner(kind, read ? id : undefined);

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (existing.error?.status === 404) {
    return (
      <PageContainer>
        <EmptyState
          icon={MagnifyingGlassIcon}
          title={messages[kind].notFound}
          action={
            <TextLink href={paths.list(kind)} variant="secondary">
              {messages[kind].title}
            </TextLink>
          }
        />
      </PageContainer>
    );
  }
  if (existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  if (!existing.data) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  return <PartnerView key={id} kind={kind} loaded={existing.data} />;
}
