import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"

type Quote = { ticker: string; price_cents: number; fetched_at: string; currency: "USD" | "MXN" };

export default function Portfolio() {
    const [ticker, setTicker] = useState("");
    const [quote, setQuote] = useState<Quote | null>(null);
    const [error, setError] = useState<string | null>(null);

    async function fetchPrice() {
        try {
          const [q] = await invoke<Quote[]>("get_prices", { tickers: [ticker] });
          setQuote(q);
          setError(null);
        } catch (e) {
          setError(String(e)); // the Err(String) from Rust
        }
      }
    
    return (
        <div>
        <Input className="mt-3" value={ticker} onChange={(e) => setTicker(e.target.value)} placeholder="e.g. IVV" />
        <Button onClick={fetchPrice}>Get Price</Button>
        {quote && <p>{quote.ticker}: ${(quote.price_cents / 100).toFixed(2)} {quote.currency}</p>}
        {error && <p style={{ color: "red" }}>{error}</p>}
        </div>
    );
}
