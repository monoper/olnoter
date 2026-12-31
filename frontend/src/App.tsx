import React from "react";
import { SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { AppSidebar } from "@/components/app-sidebar";
import { Outlet, useParams } from "react-router";
import { NavMenu } from "./components/app-menubar";
import { NoteContextMenu } from "./components/app-context-menu";

export const App = () => {
  const { noteId } = useParams();
  return (
    <>
      <SidebarProvider>
        <AppSidebar />
        <main className="flex flex-col h-screen w-full overflow-hidden">
          <div className="shrink-0">
            <NavMenu />
          </div>
          <div className="flex-1 min-h-0 overflow-hidden bg-gray-50 flex flex-col">
            <Outlet key={noteId} />
          </div>
        </main>
      </SidebarProvider>
    </>
  );
};

export default App;
