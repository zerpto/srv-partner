import { Alert, ConfirmDialog } from "@zerpto/ui";
import { useState } from "react";
import type { Partner, PartnerKind } from "../../api/types";
import { useClient } from "../../api/use-client";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";

/**
 * Confirms archiving `partner`. A `409` means it is still on open invoices or bills: the reason is
 * shown in the dialog, which stays open. `onArchived` runs after a success.
 */
export function ArchivePartnerDialog({
  kind,
  partner,
  onClose,
  onArchived,
  title,
  description,
  confirmLabel,
}: {
  kind: PartnerKind;
  partner: Partner | null;
  onClose: () => void;
  onArchived: () => void;
  /** The texts of the record's "…" menu (view and edit pages); without them, the list's. */
  title?: string;
  description?: string;
  confirmLabel?: string;
}) {
  const { t: messages } = useHost();
  const t = messages[kind];
  const client = useClient();
  const errorMessage = useErrorMessage();
  const [problem, setProblem] = useState<string | null>(null);

  return (
    <ConfirmDialog
      open={partner !== null}
      onClose={() => {
        setProblem(null);
        onClose();
      }}
      title={title ?? (partner ? t.archiveTitle(partner.name) : "")}
      description={
        <>
          {description ?? t.archiveBody}
          {problem && (
            <Alert className="mt-3" tone="error">
              {problem}
            </Alert>
          )}
        </>
      }
      confirmLabel={confirmLabel ?? messages.common.archive}
      onConfirm={async () => {
        if (!partner) return true;
        setProblem(null);
        const result = await client.archive(kind, partner.id);
        if (!result.ok) {
          setProblem(result.status === 409 ? t.archiveBlocked : errorMessage(result));
          return false;
        }
        onArchived();
        return true;
      }}
    />
  );
}
