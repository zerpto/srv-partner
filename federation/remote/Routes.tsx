import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { PageContainer } from "@zerpto/ui";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { NotFoundPage } from "./pages/not-found-page";
import type { PageProps } from "./pages/page-props";
import { PartnerFormPage } from "./pages/partner-form-page";
import { PartnerViewPage } from "./pages/partner-view-page";
import { PartnersPage } from "./pages/partners-page";
import { matchRoute } from "./router";
import "./styles.css";

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  const route = matchRoute(props.path);
  const t = messages[props.locale];
  const page: PageProps = { ...props, t };
  return (
    <HostProvider value={{ ...props, t }}>
      {route.page === "list" && <PartnersPage kind={route.kind} />}
      {route.page === "create" && <PartnerFormPage key={route.kind} kind={route.kind} />}
      {route.page === "view" && (
        <PartnerViewPage key={`${route.kind}/${route.id}`} kind={route.kind} id={route.id} />
      )}
      {route.page === "edit" && (
        <PartnerFormPage key={`${route.kind}/${route.id}`} kind={route.kind} id={route.id} />
      )}
      {route.page === "not-found" && (
        <PageContainer>
          <NotFoundPage {...page} />
        </PageContainer>
      )}
    </HostProvider>
  );
}
