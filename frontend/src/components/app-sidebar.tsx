import { Api, type NoteListEntry } from "@/api/Api";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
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
import { ChevronDownIcon, ChevronLeftIcon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { useState } from "react";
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

const DropdownChevron = ({ open }: { open: boolean }) =>
  open ? (
    <HugeiconsIcon icon={ChevronDownIcon} size={18} strokeWidth={1.5} />
  ) : (
    <HugeiconsIcon icon={ChevronLeftIcon} size={18} strokeWidth={1.5} />
  );

export const ChildNoteGroup = ({
  entry,
  idx,
}: {
  entry: NoteListEntry;
  idx: number;
}) => {
  let navigate = useNavigate();
  const [open, setOpen] = useState(false);
  console.log(entry);
  return (
    <SidebarMenuItem>
      <Collapsible
        open={open}
        onOpenChange={setOpen}
        className="group/collapsible"
      >
        <SidebarMenuButton
          key={idx}
          onClick={() => {
            if (!open) {
              setOpen(true);
            }
            navigate(`/${entry.id}`);
          }}
        >
          <span>{entry.title}</span>
        </SidebarMenuButton>
        <CollapsibleTrigger
          render={
            <SidebarMenuAction>
              {entry.child_notes && entry.child_notes.length > 0 ? (
                <DropdownChevron open={open} />
              ) : null}{" "}
              <span className="sr-only">Add Project</span>
            </SidebarMenuAction>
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
  const [open, setOpen] = useState(false);
  return (
    <SidebarMenuSub>
      <SidebarMenuSubItem>
        <Collapsible
          open={open}
          onOpenChange={setOpen}
          className="group/collapsible"
        >
          <SidebarMenuSubButton
            onClick={() => {
              if (!open) {
                setOpen(true);
              }
              navigate(`/${entry.id}`);
            }}
          >
            {entry.title}
          </SidebarMenuSubButton>
          <CollapsibleTrigger
            render={
              <SidebarMenuAction>
                {entry.child_notes && entry.child_notes.length > 0 ? (
                  <DropdownChevron open={open} />
                ) : null}{" "}
                <span className="sr-only">Add Project</span>
              </SidebarMenuAction>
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
