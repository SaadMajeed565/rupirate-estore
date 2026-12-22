import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Channel, InventorySource, Paginator, StockMovement } from '../../../types';

type Cell = { source_id: number; quantity: number; reserved: number; available: number };
type Row = {
    product_id: number;
    product_name: string;
    slug: string;
    sku?: string | null;
    variant_id?: number | null;
    variant_name?: string | null;
    available: number;
    threshold: number;
    backorder_policy: string;
    cells: Cell[];
};
type LowStock = {
    product_id: number;
    product_name: string;
    slug: string;
    variant_name?: string | null;
    available: number;
    threshold: number;
};

type Props = {
    sources: InventorySource[];
    channels: Channel[];
    sourceChannels: { source_id: number; channel_ids: number[] }[];
    rows: Row[];
    lowStock: LowStock[];
    movements: Paginator<StockMovement>;
};

function CellEditor({ row, cell }: { row: Row; cell: Cell }) {
    const [quantity, setQuantity] = useState(cell.quantity);
    const [reason, setReason] = useState('');
    const dirty = quantity !== cell.quantity;
    return (
        <div className="flex items-center gap-1.5">
            <input
                type="number"
                min={0}
                value={quantity}
                onChange={(e) => setQuantity(Number(e.target.value))}
                className="w-20 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-2 py-1.5 text-sm outline-none focus:border-[var(--color-moss)]"
                aria-label="On-hand quantity"
            />
            <span className="text-xs text-[var(--color-muted)]" title="Reserved for open orders">
                {cell.reserved > 0 ? `(${cell.reserved} reserved)` : ''}
            </span>
            {dirty && (
                <>
                    <input
                        value={reason}
                        onChange={(e) => setReason(e.target.value)}
                        placeholder="Reason"
                        className="w-28 rounded-[2px] border border-[var(--color-line)] bg-white px-2 py-1.5 text-sm outline-none focus:border-[var(--color-moss)]"
                    />
                    <button
                        type="button"
                        className="rounded-full bg-[var(--color-moss)] px-3 py-1.5 text-xs font-medium text-white"
                        onClick={() =>
                            router.post(
                                '/admin/inventory/adjust',
                                {
                                    inventory_source_id: cell.source_id,
                                    product_id: row.product_id,
                                    variant_id: row.variant_id ?? null,
                                    quantity,
                                    mode: 'set',
                                    reason: reason || null,
                                },
                                { preserveScroll: true },
                            )
                        }
                    >
                        Save
                    </button>
                </>
            )}
        </div>
    );
}

export default function Index({ sources, channels, sourceChannels, rows, lowStock, movements }: Props) {
    const transfer = useForm({
        from_source_id: sources[0]?.id ?? 0,
        to_source_id: sources[1]?.id ?? sources[0]?.id ?? 0,
        product_id: rows[0]?.product_id ?? 0,
        variant_id: (rows[0]?.variant_id ?? null) as number | null,
        quantity: 1,
    });
    const channelName = (id: number) => channels.find((channel) => channel.id === id)?.name ?? `#${id}`;

    return (
        <AdminLayout title="Inventory" active="inventory">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Inventory sources</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Checkout reserves from active sources in priority order, splitting across warehouses when needed.
                    </p>
                </div>
                <Link href="/admin/inventory/sources/create" className={primaryButtonClass}>New source</Link>
            </div>

            <div className={`${cardClass} mb-8 overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[760px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                            <tr>
                                <th className="px-5 py-3 font-medium">Source</th>
                                <th className="px-5 py-3 font-medium">Country</th>
                                <th className="px-5 py-3 font-medium">Priority</th>
                                <th className="px-5 py-3 font-medium">Channels</th>
                                <th className="px-5 py-3 font-medium">Status</th>
                                <th className="px-5 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {sources.map((source) => {
                                const assigned = sourceChannels.find((row) => row.source_id === source.id)?.channel_ids ?? [];
                                return (
                                    <tr key={source.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4 font-medium">
                                            {source.name}
                                            <span className="block text-xs font-normal text-[var(--color-muted)]">
                                                {source.code}{source.is_default ? ' · default' : ''}
                                            </span>
                                        </td>
                                        <td className="px-5 py-4">{source.country ?? '—'}</td>
                                        <td className="px-5 py-4">{source.priority}</td>
                                        <td className="px-5 py-4">{assigned.length ? assigned.map(channelName).join(', ') : 'All'}</td>
                                        <td className="px-5 py-4">
                                            <StatusBadge tone={source.is_active ? 'moss' : 'slate'}>{source.is_active ? 'Active' : 'Inactive'}</StatusBadge>
                                        </td>
                                        <td className="px-5 py-4">
                                            <div className="flex justify-end">
                                                <Link href={`/admin/inventory/sources/${source.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            </div>
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            </div>

            {lowStock.length > 0 && (
                <div className={`${cardClass} mb-8 p-5`}>
                    <h3 className="font-serif text-xl">Low stock</h3>
                    <ul className="mt-3 space-y-1.5 text-sm">
                        {lowStock.map((item, index) => (
                            <li key={index} className="flex flex-wrap items-center gap-2">
                                <Link href={`/admin/products/${item.slug}/edit`} className="font-medium hover:underline">
                                    {item.product_name}{item.variant_name ? ` — ${item.variant_name}` : ''}
                                </Link>
                                <span className="text-[var(--color-clay)]">
                                    {item.available} available (threshold {item.threshold})
                                </span>
                            </li>
                        ))}
                    </ul>
                </div>
            )}

            <h3 className="mb-3 font-serif text-xl">Stock by source</h3>
            <p className="mb-4 text-sm text-[var(--color-muted)]">Edit on-hand quantity per warehouse; changes are recorded in the movement ledger with your reason.</p>
            <div className={`${cardClass} mb-8 overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[860px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                            <tr>
                                <th className="px-5 py-3 font-medium">Product</th>
                                <th className="px-5 py-3 font-medium">Available</th>
                                {sources.map((source) => (
                                    <th key={source.id} className="px-5 py-3 font-medium">{source.name}</th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr key={`${row.product_id}-${row.variant_id ?? 0}`} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                    <td className="px-5 py-4 font-medium">
                                        {row.product_name}
                                        {row.variant_name && <span className="block text-xs font-normal text-[var(--color-muted)]">{row.variant_name}</span>}
                                        {row.sku && <span className="block text-xs font-normal text-[var(--color-muted)]">{row.sku}</span>}
                                        {row.backorder_policy !== 'deny' && (
                                            <span className="block text-xs font-normal text-[var(--color-muted)]">Backorders: {row.backorder_policy}</span>
                                        )}
                                    </td>
                                    <td className={`px-5 py-4 font-medium ${row.available <= row.threshold ? 'text-[var(--color-clay)]' : ''}`}>
                                        {row.available}
                                    </td>
                                    {row.cells.map((cell) => (
                                        <td key={cell.source_id} className="px-5 py-4">
                                            <CellEditor row={row} cell={cell} />
                                        </td>
                                    ))}
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr><td className="px-5 py-6 text-[var(--color-muted)]" colSpan={2 + sources.length}>No stock-tracked products yet.</td></tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>

            {sources.length > 1 && rows.length > 0 && (
                <form
                    className={`${cardClass} mb-8 p-5`}
                    onSubmit={(e) => {
                        e.preventDefault();
                        transfer.post('/admin/inventory/transfer', { preserveScroll: true });
                    }}
                >
                    <h3 className="font-serif text-xl">Transfer stock</h3>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
                        <select
                            className={inputClass}
                            value={`${transfer.data.product_id}:${transfer.data.variant_id ?? ''}`}
                            onChange={(e) => {
                                const [productId, variantId] = e.target.value.split(':');
                                transfer.setData((data) => ({
                                    ...data,
                                    product_id: Number(productId),
                                    variant_id: variantId ? Number(variantId) : null,
                                }));
                            }}
                        >
                            {rows.map((row) => (
                                <option key={`${row.product_id}-${row.variant_id ?? 0}`} value={`${row.product_id}:${row.variant_id ?? ''}`}>
                                    {row.product_name}{row.variant_name ? ` — ${row.variant_name}` : ''}
                                </option>
                            ))}
                        </select>
                        <select className={inputClass} value={transfer.data.from_source_id} onChange={(e) => transfer.setData('from_source_id', Number(e.target.value))}>
                            {sources.map((source) => <option key={source.id} value={source.id}>From {source.name}</option>)}
                        </select>
                        <select className={inputClass} value={transfer.data.to_source_id} onChange={(e) => transfer.setData('to_source_id', Number(e.target.value))}>
                            {sources.map((source) => <option key={source.id} value={source.id}>To {source.name}</option>)}
                        </select>
                        <input type="number" min={1} className={inputClass} value={transfer.data.quantity} onChange={(e) => transfer.setData('quantity', Number(e.target.value))} />
                        <button type="submit" disabled={transfer.processing} className={primaryButtonClass}>Transfer</button>
                    </div>
                </form>
            )}

            <h3 className="mb-3 font-serif text-xl">Stock movements</h3>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[760px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                            <tr>
                                <th className="px-5 py-3 font-medium">When</th>
                                <th className="px-5 py-3 font-medium">Kind</th>
                                <th className="px-5 py-3 font-medium">Quantity</th>
                                <th className="px-5 py-3 font-medium">Product</th>
                                <th className="px-5 py-3 font-medium">Source</th>
                                <th className="px-5 py-3 font-medium">Order</th>
                                <th className="px-5 py-3 font-medium">Reason</th>
                            </tr>
                        </thead>
                        <tbody>
                            {movements.data.map((movement) => (
                                <tr key={movement.id} className="border-t border-[var(--color-line)]">
                                    <td className="px-5 py-3 text-[var(--color-muted)]">{movement.created_at ? new Date(movement.created_at).toLocaleString() : '—'}</td>
                                    <td className="px-5 py-3 capitalize">{movement.kind.replace('_', ' ')}</td>
                                    <td className="px-5 py-3">{movement.quantity}</td>
                                    <td className="px-5 py-3">{movement.product_id ?? '—'}{movement.variant_id ? ` / variant ${movement.variant_id}` : ''}</td>
                                    <td className="px-5 py-3">{sources.find((source) => source.id === movement.inventory_source_id)?.name ?? movement.inventory_source_id ?? '—'}</td>
                                    <td className="px-5 py-3">{movement.order_id ?? '—'}</td>
                                    <td className="px-5 py-3 text-[var(--color-muted)]">{movement.reason ?? ''}</td>
                                </tr>
                            ))}
                            {movements.data.length === 0 && (
                                <tr><td className="px-5 py-6 text-[var(--color-muted)]" colSpan={7}>No movements yet.</td></tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>
            <Pagination paginator={movements} />
        </AdminLayout>
    );
}
