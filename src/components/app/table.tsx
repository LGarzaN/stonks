import { useTable, type ColumnDef, type RowData } from "@tanstack/react-table"
 
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"

interface Props {
    tracker: string,
    price: number
}

export default function Row({ tracker, price }: Props) {

    return (
        <div className="w-full flex flex-row justify-between">
            <p>{tracker}</p>
            <p>{price}</p>
        </div>

    );
}