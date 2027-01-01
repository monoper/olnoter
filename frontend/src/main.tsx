import "./index.css";
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter, Routes, Route } from "react-router";
import App from "./App";
import { NotePage } from "./pages/note-page";
import { Home } from "./pages/home";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { BulkUploadPage } from "./pages/bulk-upload";

const root = document.getElementById("root");

const queryClient = new QueryClient();

ReactDOM.createRoot(root).render(
  <QueryClientProvider client={queryClient}>
    <BrowserRouter>
      <Routes>
        <Route element={<App />}>
          <Route index element={<Home />} />
          <Route path=":noteId" element={<NotePage />} />
          <Route path="/bulk-upload" element={<BulkUploadPage />} />
        </Route>
      </Routes>
    </BrowserRouter>
  </QueryClientProvider>,
);
