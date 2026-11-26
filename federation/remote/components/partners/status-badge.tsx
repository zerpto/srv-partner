import { Badge } from "@zerpto/ui";
import type { PartnerStatus } from "../../api/types";
import { useHost } from "../../host";

export function StatusBadge({ status }: { status: PartnerStatus }) {
  const t = useHost().t.common;
  return (
    <Badge tone={status === "active" ? "success" : "neutral"} dot>
      {status === "active" ? t.active : t.archived}
    </Badge>
  );
}
