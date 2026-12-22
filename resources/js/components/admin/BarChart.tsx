type Point = [string, number];

/** Simple CSS bar chart in the admin house style (no chart library). */
export default function BarChart({
    series,
    formatValue,
}: {
    series: Point[];
    formatValue?: (value: number) => string;
}) {
    if (series.length === 0) {
        return <p className="text-sm text-[var(--color-muted)]">No data in this range yet.</p>;
    }
    const max = Math.max(...series.map(([, value]) => Math.abs(value)), 1);
    return (
        <div className="grid gap-2">
            {series.map(([label, value]) => (
                <div key={label} className="grid grid-cols-[minmax(90px,180px)_1fr_auto] items-center gap-3 text-sm">
                    <span className="truncate text-[var(--color-muted)]" title={label}>
                        {label}
                    </span>
                    <span className="h-4 overflow-hidden rounded-[2px] bg-[#f3efe8]">
                        <span
                            className="block h-full bg-[var(--color-moss)]"
                            style={{ width: `${Math.max(2, (Math.abs(value) / max) * 100)}%` }}
                        />
                    </span>
                    <span className="font-medium tabular-nums">
                        {formatValue ? formatValue(value) : value.toLocaleString()}
                    </span>
                </div>
            ))}
        </div>
    );
}
