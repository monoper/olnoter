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
import { NavLink, useNavigate } from "react-router";
import { Button } from "./ui/button";
import { Api, type CreateNote } from "@/api/Api";
import { useMutation, useQueryClient } from "@tanstack/react-query";

export const NavMenu = () => {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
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
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <SidebarTrigger />
        <NavigationMenuItem>
          <NavigationMenuLink
            render={
              <Button
                variant="outline"
                onClick={() => {
                  console.log("creating");
                  mutate({
                    title: "New Note",
                    body: "# New Note",
                  });
                }}
              />
            }
          >
            New Item
          </NavigationMenuLink>
        </NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  );
};
