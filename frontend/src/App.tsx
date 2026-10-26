import React from "react";
import { SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { AppSidebar } from "@/components/app-sidebar";
import { Outlet } from "react-router";
import { NavMenu } from "./components/app-menubar";

export const App = () => {
  return (
    <>
    <SidebarProvider>
      <AppSidebar />
      <main className="flex flex-col h-screen w-full overflow-hidden">
    <div className="shrink-0">
      <NavMenu />
    </div>
      <div className="flex-1 min-h-0 p-4">
        <Outlet />
      </div>
      </main>
    </SidebarProvider>
    </>
  )
}

export default App;