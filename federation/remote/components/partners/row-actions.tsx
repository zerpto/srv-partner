/**
 * The "…" menu at the end of a list row: View, Edit, and Archive or Restore. Archiving asks first
 * (the dialog is `dialog`, rendered once by the list); both reload the list afterwards.
 */
import {
  ArchiveBoxIcon,
  ArrowUturnLeftIcon,
  EyeIcon,
  PencilSquareIcon,
} from "@heroicons/react/20/solid";
import { type Column, RowMenu } from "@zerpto/ui";
import { useState } from "react";
import type { Partner, PartnerKind } from "../../api/types";
import { useClient } from "../../api/use-client";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { partnerAccess } from "../../permissions";
import { paths } from "../../router";
import { ArchivePartnerDialog } from "./archive-partner-dialog";

export function useRowActions(kind: PartnerKind, reload: () => void) {
  const { t: messages, permissions, navigate, notify } = useHost();
  const t = messages[kind];
  const client = useClient();
  const errorMessage = useErrorMessage();
  const { manage } = partnerAccess(permissions, kind);
  const [archiving, setArchiving] = useState<Partner | null>(null);

  async function restore(partner: Partner) {
    const result = await client.restore(kind, partner.id);
    notify?.(
      result.ok ? t.restoredToast(partner.name) : errorMessage(result),
      result.ok ? "success" : "error",
    );
    if (result.ok) reload();
  }

  const column: Column<Partner> = {
    id: "menu",
    header: messages.list.actions,
    srOnly: true,
    narrow: true,
    cell: (partner) => (
      <RowMenu
        label={messages.list.actions}
        items={[
          {
            label: messages.list.view,
            icon: EyeIcon,
            onClick: () => navigate(paths.partner(kind, partner.id)),
          },
          {
            label: messages.list.edit,
            icon: PencilSquareIcon,
            onClick: () => navigate(paths.edit(kind, partner.id)),
            hidden: !manage || partner.status === "archived",
          },
          {
            label: messages.common.archive,
            icon: ArchiveBoxIcon,
            tone: "danger",
            onClick: () => setArchiving(partner),
            hidden: !manage || partner.status === "archived",
          },
          {
            label: messages.common.restore,
            icon: ArrowUturnLeftIcon,
            onClick: () => void restore(partner),
            hidden: !manage || partner.status !== "archived",
          },
        ]}
      />
    ),
  };

  const dialog = (
    <ArchivePartnerDialog
      kind={kind}
      partner={archiving}
      onClose={() => setArchiving(null)}
      onArchived={() => {
        if (archiving) notify?.(t.archivedToast(archiving.name));
        reload();
      }}
    />
  );

  return { column, dialog };
}
