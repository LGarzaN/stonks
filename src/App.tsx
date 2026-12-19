import { useState } from "react";
import Header from "@/components/app/header"
import Portfolio from "./components/app/portfolio";
import Tracker from "./components/app/tracker";
import { Toaster } from "./components/ui/sonner";

export type Page = "portfolio" | "tracker";

export default function App() {
  const [page, setPage] = useState<Page>("portfolio");

  return (
    <main className="bg-background h-full flex flex-col p-2 ">
      <Header page={page} setPage={setPage}/>
      <div key={page} className="animate-in fade-in slide-in-from-top-2 duration-400 motion-reduce:animate-none h-full w-full flex flex-col">
          {page == "portfolio" ? <Portfolio/> : <Tracker/>}
      </div>
      <Toaster theme="dark" position="bottom-right" richColors />
    </main>
  );
}
