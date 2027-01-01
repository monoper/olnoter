import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
  navigationMenuTriggerStyle,
} from "@/components/ui/navigation-menu";
import { SidebarTrigger } from "./ui/sidebar";
import { Link, NavLink, useNavigate, useParams } from "react-router";
import { Button } from "./ui/button";
import { Api, type CreateNote } from "@/api/Api";
import { useMutation, useQueryClient } from "@tanstack/react-query";

export const NavMenu = () => {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const { noteId } = useParams();
  const { mutate, isPending } = useMutation({
    mutationFn: async (newPost: { title: string; body: string }) => {
      const api = new Api();
      const response = await api.notes.createNote({
        title: newPost.title,
        content: newPost.body,
      });
      if (!response.ok) throw new Error("Failed to create post");
      return await response.text();
    },
    onSuccess: (result) => {
      // Invalidate and refetch queries to update the UI
      queryClient.invalidateQueries({ queryKey: ["notes"] });
      navigate(`/${result}`);
    },
  });
  const addChild = useMutation({
    mutationFn: async (newPost: {
      parentId: string;
      title: string;
      body: string;
    }) => {
      const api = new Api();
      const response = await api.notes.createChildNote(newPost.parentId, {
        title: newPost.title,
        content: newPost.body,
      });
      if (!response.ok) throw new Error("Failed to create post");
      return await response.text();
    },
    onSuccess: (result) => {
      // Invalidate and refetch queries to update the UI
      queryClient.invalidateQueries({ queryKey: ["notes"] });
      navigate(`/${result}`);
    },
  });
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <SidebarTrigger />
        {noteId && (
          <NavigationMenuItem>
            <NavigationMenuLink
              render={
                <Button
                  variant="outline"
                  onClick={() => {
                    addChild.mutate({
                      parentId: noteId,
                      title: "New Note",
                      body: "# New Note",
                    });
                  }}
                />
              }
            >
              New Child Note
            </NavigationMenuLink>
          </NavigationMenuItem>
        )}
        <NavigationMenuLink
          render={
            <Button
              variant="outline"
              onClick={() => {
                mutate({
                  title: "New Note",
                  body: "# New Note",
                });
              }}
            />
          }
        >
          New Note
        </NavigationMenuLink>
        <NavigationMenuLink
          render={
            <Link
              to={{
                pathname: "/bulk-upload",
              }}
            >
              Upload
            </Link>
          }
        ></NavigationMenuLink>
      </NavigationMenuList>
    </NavigationMenu>
  );
};
