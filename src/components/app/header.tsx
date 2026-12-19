import { Button } from "@/components/ui/button";
import type { Page } from "@/App";

interface HeaderProps {
  page: Page;
  setPage: (page: Page) => void;
}

export default function Header({ page, setPage }: HeaderProps) {
  return (
    <div className="flex w-full h-10 flex-row font-bold border-b">
      <div className="flex h-full w-1/3 items-center pl-4">
        <h1 className="text-lg">Stonks</h1>
      </div>

      <div className="flex h-full w-1/3 items-center justify-center">
        <div className="relative flex items-center gap-1 p-1 h-8 w-full rounded-full bg-card border">
            <div
                className={`absolute top-1 bottom-1 left-1 w-[calc(50%-6px)] rounded-full border bg-background
                            transition-transform duration-300 ease-out motion-reduce:transition-none
                            ${page === "tracker" ? "translate-x-[calc(100%+4px)]" : "translate-x-0"}`}
            />
            <Button
                variant="ghost"
                onClick={() => setPage("portfolio")}
                className={`relative z-10 flex-1 h-full rounded-full transition-colors
                            hover:bg-transparent dark:hover:bg-transparent
                            ${page === "portfolio" ? "text-foreground" : "text-muted-foreground"}`}
            >
                My Portfolio
            </Button>
            <Button
                variant="ghost"
                onClick={() => setPage("tracker")}
                className={`relative z-10 flex-1 h-full rounded-full transition-colors
                            hover:bg-transparent dark:hover:bg-transparent
                            ${page === "tracker" ? "text-foreground" : "text-muted-foreground"}`}
            >
                Stock Tracker
            </Button>
            </div>
      </div>

      <div className="w-1/3" /> {/* right column, empty for now */}
    </div>
  );
}