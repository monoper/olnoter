import { Api, type NoteListEntry } from "@/api/Api";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from "@/components/ui/sidebar";
import { useQuery } from "@tanstack/react-query";
import { useNavigate } from "react-router";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";

export function AppSidebar() {
  // Queries
  const query = useQuery({
    queryKey: ["notes"],
    queryFn: async () => {
      const api = new Api();
      return (await api.notes.getNotes()).data;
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
        <SidebarGroup>
          <SidebarGroupContent>
            {query.isFetched &&
              query.data &&
              query.data.map((e, i) => <ChildNoteGroup entry={e} idx={i} />)}
          </SidebarGroupContent>
        </SidebarGroup>
        <SidebarGroup />
      </SidebarContent>
      <SidebarFooter />
    </Sidebar>
  );
}
export const ChildNoteGroup = ({
  entry,
  idx,
}: {
  entry: NoteListEntry;
  idx: number;
}) => {
  let navigate = useNavigate();
  console.log(entry);
  return (
    <SidebarMenuItem>
      <Collapsible className="group/collapsible">
        <CollapsibleTrigger
          render={
            <SidebarMenuButton
              key={idx}
              onClick={() => navigate(`/${entry.id}`)}
            >
              <span>{entry.title}</span>
            </SidebarMenuButton>
          }
        />
        {entry.child_notes && entry.child_notes.length > 0 && (
          <CollapsibleContent>
            {entry.child_notes.map((v) => (
              <SubMenuChild entry={v} />
            ))}
          </CollapsibleContent>
        )}
      </Collapsible>
    </SidebarMenuItem>
  );
};
const SubMenuChild = ({ entry }: { entry: NoteListEntry }) => {
  let navigate = useNavigate();
  return (
    <SidebarMenuSub>
      <SidebarMenuSubItem>
        <Collapsible className="group/collapsible">
          <CollapsibleTrigger
            render={
              <SidebarMenuSubButton onClick={() => navigate(`/${entry.id}`)}>
                {entry.title}
              </SidebarMenuSubButton>
            }
          />
          {entry.child_notes && entry.child_notes.length > 0 && (
            <CollapsibleContent>
              {entry.child_notes.map((v) => (
                <SubMenuChild entry={v} />
              ))}
            </CollapsibleContent>
          )}
        </Collapsible>
      </SidebarMenuSubItem>
    </SidebarMenuSub>
  );
};
