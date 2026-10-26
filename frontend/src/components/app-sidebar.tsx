import { Api } from "@/api/Api";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "react-router";

export function AppSidebar() {
  let navigate = useNavigate();

  // Queries
  const query = useQuery({
    queryKey: ["documents"],
    queryFn: async () => {
      const api = new Api();
      return (await api.notes.getDocuments()).data;
    },
  });
  return (
    <Sidebar>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>Test</SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        {query.isFetched && query.data && (
          <SidebarGroup>
            {query.data.map((e) => (
              <SidebarMenuButton onClick={() => navigate(`/${e.id}`)}>
                {e.title}
              </SidebarMenuButton>
            ))}
          </SidebarGroup>
        )}
        <SidebarGroup />
      </SidebarContent>
      <SidebarFooter />
    </Sidebar>
  );
}
