import { invoke } from "@tauri-apps/api/core";
import { Button } from "../ui/button";
import { Input } from "../ui/input";
import { useEffect, useState } from "react";
import { toast } from "sonner";

export default function Tracker() {
    const [stockInput, setStockInput] = useState<string>("");
    const [trackedStocks, setTrackedStocks] = useState<string[]>([]);

    async function addStock() {
        if (stockInput.trim() === "") { return; }
        try {
            await invoke<null>("add_tracked_stock", { ticker: stockInput.trim().toUpperCase()});
            toast.success(`Added "${stockInput}" to tracked tickers`);
            setStockInput("");
            await getTrackedStocks();
        } catch (error) {
            toast.error(String(error));
        }
    }

    async function getTrackedStocks() {
        try {
            const stocks = await invoke<string[]>("get_tracked_stocks", {});
            setTrackedStocks(stocks);
        } catch (error) {
            toast.error(String(error));
        }
    }

    useEffect(() => {
        getTrackedStocks();
    }, [])
    return (
        <div className="flex flex-col w-full">
            <div className="flex flex-row mt-4 w-full h-10 items-center space-x-3">
                <p className="text-sm">Add Stock to track: </p>
                <Input className="w-40" placeholder="Eg. IVV" onChange={(e) => setStockInput(e.target.value)} value={stockInput}></Input>
                <Button onClick={addStock}>Add</Button>
            </div>
            <div className="flex flex-col mt-4 w-full">
                {trackedStocks.length === 0 ? (
                    <p className="text-sm text-muted-foreground">No stocks tracked yet.</p>
                    ) : (
                    trackedStocks.map((stock) => <p key={stock}>{stock}</p>)
                )}
            </div>

        </div>
    );
}