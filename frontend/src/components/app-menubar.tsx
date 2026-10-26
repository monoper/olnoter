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

export const NavMenu = () => {
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <SidebarTrigger />
        <NavigationMenuItem>New Item</NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  );
};
