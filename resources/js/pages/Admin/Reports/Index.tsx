import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import BarChart from '../../../components/admin/BarChart';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import {
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type ReportTable = {
    key: string;
    title: string;
    headings: string[];
    rows: string[][];
    series: [string, number][];
};
type Channel = { id: number; name: string; code: string };
type Traffic = { configured: boolean; visitors?: number; page_views?: number; error?: string };

export default function ReportsIndex({
    reports,
    selected,
    table,
    channels,
    filters,
    traffic,
}: {
    reports: { key: string; title: string }[];
    selected: string;
    table: ReportTable | null;
    channels: Channel[];
    filters: { from: string | null; to: string | null; channel_id: number | null };
    traffic: Traffic;
}) {
    const [from, setFrom] = useState(filters.from ?? '');
    const [to, setTo] = useState(filters.to ?? '');
    const [channelId, setChannelId] = useState(filters.channel_id ? String(filters.channel_id) : '');

    function query(report: string) {
        const params = new URLSearchParams({ report });
        if (from) params.set('from', from);
        if (to) params.set('to', to);
        if (channelId) params.set('channel_id', channelId);
        return params.toString();
    }

    function apply(e: React.FormEvent) {
        e.preventDefault();
        router.get(`/admin/reports?${query(selected)}`, {}, { preserveScroll: true });
    }

    const moneySeries =
        selected.startsWith('sales') ||
        ['tax', 'shipping', 'refunds', 'customers_top', 'coupon_usage', 'abandoned_carts'].includes(selected);

    return (
        <AdminLayout title="Reports" active="reports">
            <div className="grid gap-6">
                <section className={`${cardClass} p-6`}>
                    <form onSubmit={apply} className="flex flex-wrap items-end gap-4">
                        <label className="grid gap-1 text-sm">
                            <span className="text-[var(--color-muted)]">From</span>
                            <input
                                type="date"
                                value={from}
                                onChange={(e) => setFrom(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <label className="grid gap-1 text-sm">
                            <span className="text-[var(--color-muted)]">To</span>
                            <input
                                type="date"
                                value={to}
                                onChange={(e) => setTo(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <label className="grid gap-1 text-sm">
                            <span className="text-[var(--color-muted)]">Channel</span>
                            <select
                                value={channelId}
                                onChange={(e) => setChannelId(e.target.value)}
                                className={selectClass}
                            >
                                <option value="">All channels</option>
                                {channels.map((channel) => (
                                    <option key={channel.id} value={channel.id}>
                                        {channel.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <button type="submit" className={primaryButtonClass}>
                            Apply filters
                        </button>
                        {table && (
                            <a
                                href={`/admin/reports/${selected}/export?${query(selected)}`}
                                className={secondaryButtonClass}
                            >
                                Export CSV
                            </a>
                        )}
                    </form>
                    <div className="mt-5 flex flex-wrap gap-2">
                        {reports.map((report) => (
                            <Link
                                key={report.key}
                                href={`/admin/reports?${query(report.key)}`}
                                className={`rounded-full border px-3.5 py-1.5 text-sm transition ${
                                    report.key === selected
                                        ? 'border-[var(--color-moss)] bg-success-soft font-medium text-success'
                                        : 'border-[var(--color-line)] text-[var(--color-muted)] hover:text-[var(--color-ink)]'
                                }`}
                            >
                                {report.title}
                            </Link>
                        ))}
                    </div>
                </section>

                {traffic.configured && (
                    <section className={`${cardClass} p-6`}>
                        <h2 className="font-serif text-2xl tracking-tight">Storefront traffic</h2>
                        {traffic.error ? (
                            <p className="mt-2 text-sm text-danger">Traffic report unavailable: {traffic.error}</p>
                        ) : (
                            <p className="mt-2 text-sm text-[var(--color-muted)]">
                                {traffic.visitors?.toLocaleString()} visitors · {traffic.page_views?.toLocaleString()}{' '}
                                page views in range.
                            </p>
                        )}
                    </section>
                )}

                {table && (
                    <section className={cardClass}>
                        <div className="p-6 pb-0">
                            <h2 className="font-serif text-2xl tracking-tight">{table.title}</h2>
                            <div className="mt-5">
                                <BarChart
                                    series={table.series}
                                    formatValue={
                                        moneySeries
                                            ? (value) =>
                                                  (value / 100).toLocaleString(undefined, { minimumFractionDigits: 2 })
                                            : undefined
                                    }
                                />
                            </div>
                        </div>
                        <div className="mt-6">
                            <DataGrid
                                id={`admin-reports-${selected}`}
                                rows={table.rows.map((cells, index) => ({ index, cells }))}
                                rowId={(row) => row.index}
                                pageSize={15}
                                searchText={(row) => row.cells.join(' ')}
                                searchPlaceholder="Search report rows..."
                                emptyTitle="Nothing in this range"
                                massActions={[
                                    {
                                        value: 'export',
                                        label: 'Export selected CSV',
                                        run: (ids) =>
                                            exportSelectionCsv(
                                                `${selected}-selected.csv`,
                                                table.rows.filter((_, index) => ids.includes(index)),
                                                table.headings.map((heading, cellIndex) => ({
                                                    label: heading.replaceAll('_', ' '),
                                                    value: (cells: string[]) => cells[cellIndex] ?? '',
                                                })),
                                            ),
                                    },
                                ]}
                                columns={table.headings.map((heading, cellIndex) => ({
                                    key: `${heading}-${cellIndex}`,
                                    label: heading.replaceAll('_', ' '),
                                    hideOnMobile: cellIndex >= 2,
                                    sortValue: (row: { cells: string[] }) => {
                                        const value = row.cells[cellIndex] ?? '';
                                        const numeric = Number(value.replaceAll(',', ''));
                                        return value.trim() !== '' && Number.isFinite(numeric) ? numeric : value;
                                    },
                                    render: (row: { cells: string[] }) => (
                                        <span className="tabular-nums">{row.cells[cellIndex] ?? ''}</span>
                                    ),
                                }))}
                            />
                        </div>
                    </section>
                )}
            </div>
        </AdminLayout>
    );
}
