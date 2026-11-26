import { ArrowDownTrayIcon, PencilSquareIcon, PlusIcon } from "@heroicons/react/20/solid";
import { BuildingStorefrontIcon, UserGroupIcon } from "@heroicons/react/24/outline";
import { Alert, Badge, Button, DocFigure, DocumentPage, TextLink } from "@zerpto/ui";
import { takeFlash } from "@zerpto/ui/extension-kit";
import { useState } from "react";
import type { Partner, PartnerKind } from "../../api/types";
import { useBaseCurrency } from "../../api/use-form-lookups";
import { useHost } from "../../host";
import { formatMoney } from "../../lib/format";
import { useBreadcrumbs } from "../../lib/use-breadcrumbs";
import { canCreateOrder, partnerAccess } from "../../permissions";
import { newOrderPath, paths } from "../../router";
import { ContactLine } from "./contact-line";
import { ContactsCard } from "./contacts-card";
import { DocumentsCard } from "./documents-card";
import { PartnerAbout } from "./partner-about";
import { useRecordMenu } from "./record-menu";
import { SoonButton, SoonCard, SoonFigure } from "../soon";
import { StatusBadge } from "./status-badge";
import { useVendorFilesView } from "./vendor-files";

/**
 * A customer or vendor as a document page: the header with how to reach them, the contacts, and
 * the documents other services hold with them, and the record's facts beside them. Read only apart
 * from Edit and the "…" menu beside it (archive and restore, the same menu as on the edit page),
 * and the link to a new order.
 */
export function PartnerView({ kind, loaded }: { kind: PartnerKind; loaded: Partner }) {
  const { t: messages, permissions, locale } = useHost();
  const t = messages[kind];
  const tp = messages.partner;
  const tc = messages.common;
  const ts = messages.soon;
  const td = messages.detail;
  const vendor = kind === "vendors";
  const currency = useBaseCurrency();
  const { manage } = partnerAccess(permissions, kind);
  const [partner, setPartner] = useState(loaded);
  const [problem, setProblem] = useState<string | null>(null);
  // The notice left by the form that sent the user here (saved).
  const [notice, setNotice] = useState<string | null>(takeFlash);
  const files = useVendorFilesView(loaded.id, vendor);
  const archived = partner.status === "archived";
  const limit = partner.credit_limit;
  useBreadcrumbs([{ label: t.title, href: paths.list(kind) }, { label: partner.name }]);

  const recordMenu = useRecordMenu({
    kind,
    partner,
    onChange: setPartner,
    onProblem: setProblem,
    // A banner on this page where the host has no toasts.
    onNotice: setNotice,
    // The primary Restore button below is enough; the menu does not repeat it.
    restoreInMenu: false,
  });

  return (
    <DocumentPage
      icon={kind === "customers" ? UserGroupIcon : BuildingStorefrontIcon}
      kind={t.kind}
      title={partner.name}
      pills={
        <>
          <StatusBadge status={partner.status} />
          {partner.vat_registered && <Badge tone="brand">{messages.detail.pkp}</Badge>}
        </>
      }
      action={
        manage && archived ? (
          <Button loading={recordMenu.restoring} onClick={recordMenu.restore}>
            {tc.restore}
          </Button>
        ) : undefined
      }
      tools={
        <>
          {manage && !archived && (
            <TextLink href={paths.edit(kind, partner.id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {tc.edit}
            </TextLink>
          )}
          
          {!archived && canCreateOrder(permissions, kind) && (
            <TextLink href={newOrderPath(kind, partner.id)} variant="secondary">
              <PlusIcon aria-hidden="true" className="size-4" />
              {vendor ? td.newPurchaseOrder : td.newSalesOrder}
            </TextLink>
          )}
          <SoonButton icon={ArrowDownTrayIcon} hint={ts.statementHint}>
            {ts.statement}
          </SoonButton>
          {recordMenu.menu}
        </>
      }
      party={<ContactLine partner={partner} />}
      flow={
        (notice || problem || archived) && (
          <div className="space-y-3">
            {notice && <Alert tone="info">{notice}</Alert>}
            {problem && <Alert tone="error">{problem}</Alert>}
            {archived && <Alert tone="info">{tp.archivedNote}</Alert>}
          </div>
        )
      }
      figures={
        <>
          <DocFigure
            label={td.creditLimit}
            value={
              limit == null
                ? td.noLimit
                : /[1-9]/.test(limit)
                  ? formatMoney(limit, currency, locale)
                  : td.noCredit
            }
          />
          <DocFigure label={td.paymentTerms} value={tp.days(partner.payment_terms_days)} />
          <SoonFigure label={ts.outstanding} hint={ts.figuresHint} />
          <SoonFigure label={ts.overdue} hint={ts.figuresHint} />
          <SoonFigure label={ts.openOrders} hint={ts.figuresHint} />
        </>
      }
      main={
        <>
          <ContactsCard contacts={partner.contacts} />
          <DocumentsCard kind={kind} partnerId={partner.id} />
          <SoonCard
            title={vendor ? ts.vendorItems : ts.customerItems}
            note={vendor ? ts.vendorItemsNote : ts.customerItemsNote}
          />
          {vendor && files.card}
        </>
      }
      aside={<PartnerAbout kind={kind} partner={partner} />}
      overlay={
        <>
          {recordMenu.dialog}
          {files.preview}
        </>
      }
    />
  );
}
