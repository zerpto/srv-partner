/**
 * The "…" menu of one customer or vendor, the same on its view page (beside Edit) and its edit
 * page (top right, under the name): Archive, which asks first, or Restore. Record actions live top
 * right; the edit page's bottom bar is only for the form. Both take effect at once and hand the
 * fresh record back through `onChange`.
 */
import { ArchiveBoxIcon, ArrowUturnLeftIcon } from "@heroicons/react/20/solid";
import { RowMenu, type RowMenuItem } from "@zerpto/ui";
import { useState } from "react";
import type { Partner, PartnerKind } from "../../api/types";
import { useClient } from "../../api/use-client";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { partnerAccess } from "../../permissions";
import { ArchivePartnerDialog } from "./archive-partner-dialog";

export function useRecordMenu({
  kind,
  partner,
  onChange,
  onProblem,
  onNotice,
  restoreInMenu = true,
  variant = "button",
}: {
  kind: PartnerKind;
  /** The saved record; none (a new one) shows no menu. */
  partner: Partner | undefined;
  /** The record after an archive or restore. */
  onChange: (partner: Partner) => void;
  /** What went wrong with a restore; `null` clears it when one starts. */
  onProblem: (message: string | null) => void;
  /** Where a success is told when the host has no toasts. */
  onNotice?: (message: string) => void;
  /** Off where the page has its own Restore button (the view page). */
  restoreInMenu?: boolean;
  /** `button` beside other buttons; `row`, the quiet icon, beside text (the edit page). */
  variant?: "button" | "row";
}) {
  const { t: messages, permissions, notify } = useHost();
  const t = messages[kind];
  const client = useClient();
  const errorMessage = useErrorMessage();
  const { manage } = partnerAccess(permissions, kind);
  const [archiving, setArchiving] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const archived = partner?.status === "archived";

  /** A toast where the host has one, otherwise the caller's notice. */
  function tell(message: string) {
    if (notify) notify(message);
    else onNotice?.(message);
  }

  async function onArchived() {
    if (!partner) return;
    onProblem(null);
    setArchiving(false);
    tell(t.archivedToast(partner.name));
    // The `204` has no body: read the record again.
    const result = await client.get(kind, partner.id);
    onChange(result.ok ? result.data : { ...partner, status: "archived" });
  }

  async function restore() {
    if (!partner || restoring) return;
    onProblem(null);
    setRestoring(true);
    const result = await client.restore(kind, partner.id);
    if (result.ok) {
      onChange(result.data);
      tell(t.restoredToast(result.data.name));
    } else if (result.status === 409) {
      // Not archived any more: someone else restored it.
      const current = await client.get(kind, partner.id);
      if (current.ok) onChange(current.data);
      else onProblem(errorMessage(current));
    } else {
      onProblem(errorMessage(result));
    }
    setRestoring(false);
  }

  const items: RowMenuItem[] = [
    {
      label: t.archiveLabel,
      icon: ArchiveBoxIcon,
      tone: "danger",
      hidden: !partner || !manage || archived,
      onClick: () => setArchiving(true),
    },
    {
      label: t.restoreLabel,
      icon: ArrowUturnLeftIcon,
      hidden: !partner || !manage || !archived || !restoreInMenu,
      onClick: () => void restore(),
    },
  ];

  // `RowMenu` renders nothing when every item is hidden.
  const menu = <RowMenu variant={variant} label={messages.list.actions} items={items} />;

  const dialog = partner && (
    <ArchivePartnerDialog
      kind={kind}
      partner={archiving ? partner : null}
      title={t.archiveLabel}
      description={t.formArchiveBody}
      confirmLabel={t.archiveLabel}
      onClose={() => setArchiving(false)}
      onArchived={onArchived}
    />
  );

  return { menu, dialog, restore, restoring, hasItems: items.some((item) => !item.hidden) };
}
