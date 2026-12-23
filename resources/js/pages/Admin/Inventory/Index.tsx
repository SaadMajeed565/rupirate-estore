import { Link, router, useForm } from '@inertiajs/react';
import { formatDate } from '../../../lib/date';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { inventoryTabs } from '../../../components/admin/hubs';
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
    tab: string;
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
                className="w-20 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-2 py-1.5 text-sm focus:border-[var(--color-moss)]"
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
                        className="w-28 rounded-[2px] border border-[var(--color-line)] bg-surface px-2 py-1.5 text-sm focus:border-[var(--color-moss)]"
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

export default function Index({ tab, sources, channels, sourceChannels, rows, lowStock, movements }: Props) {
    const transfer = useForm({
        from_source_id: sources[0]?.id ?? 0,
        to_source_id: sources[1]?.id ?? sources[0]?.id ?? 0,
        product_id: rows[0]?.product_id ?? 0,
        variant_id: (rows[0]?.variant_id ?? null) as number | null,
        quantity: 1,
    });
    const channelName = (id: number) => channels.find((channel) => channel.id === id)?.name ?? `#${id}`;
    const assignedChannels = (sourceId: number) =>
        sourceChannels.find((row) => row.source_id === sourceId)?.channel_ids ?? [];
    const stockRowIds = new Map(rows.map((row, index) => [row, index]));

    return (
        <AdminLayout title="Inventory" active="inventory">
            <AdminTabs tabs={inventoryTabs} active={tab} label="Inventory sections" />
            {tab === 'sources' && (
                <>
                    <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                        <div>
                            <h2 className="font-serif text-2xl text-[var(--color-ink)]">Inventory sources</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                Checkout reserves from active sources in priority order, splitting across warehouses
                                when needed.
                            </p>
                        </div>
                        <Link href="/admin/inventory/sources/create" className={primaryButtonClass}>
                            New source
                        </Link>
                    </div>

                    <div className={`${cardClass} mb-8 overflow-hidden`}>
                        <DataGrid
                            id="admin-inventory-sources"
                            rows={sources}
                            rowId={(source) => source.id}
                            searchText={(source) =>
                                `${source.name} ${source.code} ${source.country ?? ''} ${assignedChannels(source.id).map(channelName).join(' ')}`
                            }
                            searchPlaceholder="Search sources..."
                            pageSize={10}
                            emptyTitle="No inventory sources yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'inventory-sources.csv',
                                            sources.filter((source) => ids.includes(source.id)),
                                            [
                                                { label: 'ID', value: (source) => source.id },
                                                { label: 'Source', value: (source) => source.name },
                                                { label: 'Code', value: (source) => source.code },
                                                { label: 'Country', value: (source) => source.country ?? '' },
                                                { label: 'Priority', value: (source) => source.priority },
                                                {
                                                    label: 'Default',
                                                    value: (source) => (source.is_default ? 'Yes' : 'No'),
                                                },
                                                {
                                                    label: 'Channels',
                                                    value: (source) => {
                                                        const assigned = assignedChannels(source.id);
                                                        return assigned.length
                                                            ? assigned.map(channelName).join(', ')
                                                            : 'All';
                                                    },
                                                },
                                                {
                                                    label: 'Status',
                                                    value: (source) => (source.is_active ? 'Active' : 'Inactive'),
                                                },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'source',
                                    label: 'Source',
                                    sortValue: (source) => source.name,
                                    render: (source) => (
                                        <span className="font-medium">
                                            {source.name}
                                            <span className="block text-xs font-normal text-[var(--color-muted)]">
                                                {source.code}
                                                {source.is_default ? ' · default' : ''}
                                            </span>
                                        </span>
                                    ),
                                },
                                {
                                    key: 'country',
                                    label: 'Country',
                                    hideOnMobile: true,
                                    sortValue: (source) => source.country ?? '',
                                    render: (source) => source.country ?? '—',
                                },
                                {
                                    key: 'priority',
                                    label: 'Priority',
                                    hideOnMobile: true,
                                    sortValue: (source) => source.priority,
                                    render: (source) => source.priority,
                                },
                                {
                                    key: 'channels',
                                    label: 'Channels',
                                    hideOnMobile: true,
                                    render: (source) => {
                                        const assigned = assignedChannels(source.id);
                                        return assigned.length ? assigned.map(channelName).join(', ') : 'All';
                                    },
                                },
                                {
                                    key: 'status',
                                    label: 'Status',
                                    sortValue: (source) => (source.is_active ? 'active' : 'inactive'),
                                    render: (source) => (
                                        <StatusBadge tone={source.is_active ? 'moss' : 'slate'}>
                                            {source.is_active ? 'Active' : 'Inactive'}
                                        </StatusBadge>
                                    ),
                                },
                                {
                                    key: 'actions',
                                    label: 'Actions',
                                    align: 'right',
                                    render: (source) => (
                                        <div className="flex justify-end">
                                            <Link
                                                href={`/admin/inventory/sources/${source.id}/edit`}
                                                className={secondaryButtonClass}
                                            >
                                                Edit
                                            </Link>
                                        </div>
                                    ),
                                },
                            ]}
                        />
                    </div>
                </>
            )}
            {tab === 'stock' && (
                <>
                    {lowStock.length > 0 && (
                        <div className={`${cardClass} mb-8 p-5`}>
                            <h3 className="font-serif text-xl">Low stock</h3>
                            <ul className="mt-3 space-y-1.5 text-sm">
                                {lowStock.map((item, index) => (
                                    <li key={index} className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={`/admin/products/${item.slug}/edit`}
                                            className="font-medium hover:underline"
                                        >
                                            {item.product_name}
                                            {item.variant_name ? ` — ${item.variant_name}` : ''}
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
                    <p className="mb-4 text-sm text-[var(--color-muted)]">
                        Edit on-hand quantity per warehouse; changes are recorded in the movement ledger with your
                        reason.
                    </p>
                    <div className={`${cardClass} mb-8 overflow-hidden`}>
                        <DataGrid
                            id="admin-inventory-stock"
                            rows={rows}
                            rowId={(row) => stockRowIds.get(row) ?? 0}
                            searchText={(row) => `${row.product_name} ${row.variant_name ?? ''} ${row.sku ?? ''}`}
                            searchPlaceholder="Search products..."
                            pageSize={25}
                            emptyTitle="No stock-tracked products yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'inventory-stock.csv',
                                            ids.map((id) => rows[id]).filter(Boolean),
                                            [
                                                { label: 'Product', value: (row) => row.product_name },
                                                { label: 'Variant', value: (row) => row.variant_name ?? '' },
                                                { label: 'SKU', value: (row) => row.sku ?? '' },
                                                { label: 'Available', value: (row) => row.available },
                                                { label: 'Threshold', value: (row) => row.threshold },
                                                { label: 'Backorder policy', value: (row) => row.backorder_policy },
                                                ...sources.flatMap((source) => [
                                                    {
                                                        label: `${source.name} on hand`,
                                                        value: (row: Row) =>
                                                            row.cells.find((cell) => cell.source_id === source.id)
                                                                ?.quantity ?? '',
                                                    },
                                                    {
                                                        label: `${source.name} reserved`,
                                                        value: (row: Row) =>
                                                            row.cells.find((cell) => cell.source_id === source.id)
                                                                ?.reserved ?? '',
                                                    },
                                                ]),
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'product',
                                    label: 'Product',
                                    sortValue: (row) => row.product_name,
                                    render: (row) => (
                                        <span className="font-medium">
                                            {row.product_name}
                                            {row.variant_name && (
                                                <span className="block text-xs font-normal text-[var(--color-muted)]">
                                                    {row.variant_name}
                                                </span>
                                            )}
                                            {row.sku && (
                                                <span className="block text-xs font-normal text-[var(--color-muted)]">
                                                    {row.sku}
                                                </span>
                                            )}
                                            {row.backorder_policy !== 'deny' && (
                                                <span className="block text-xs font-normal text-[var(--color-muted)]">
                                                    Backorders: {row.backorder_policy}
                                                </span>
                                            )}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'available',
                                    label: 'Available',
                                    sortValue: (row) => row.available,
                                    render: (row) => (
                                        <span
                                            className={`font-medium ${row.available <= row.threshold ? 'text-[var(--color-clay)]' : ''}`}
                                        >
                                            {row.available}
                                        </span>
                                    ),
                                },
                                ...sources.map((source, index) => ({
                                    key: `source-${source.id}`,
                                    label: source.name,
                                    hideOnMobile: index > 0,
                                    sortValue: (row: Row) =>
                                        row.cells.find((cell) => cell.source_id === source.id)?.quantity ?? 0,
                                    render: (row: Row) => {
                                        const cell = row.cells.find((item) => item.source_id === source.id);
                                        return cell ? <CellEditor row={row} cell={cell} /> : '—';
                                    },
                                })),
                            ]}
                        />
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
                                        <option
                                            key={`${row.product_id}-${row.variant_id ?? 0}`}
                                            value={`${row.product_id}:${row.variant_id ?? ''}`}
                                        >
                                            {row.product_name}
                                            {row.variant_name ? ` — ${row.variant_name}` : ''}
                                        </option>
                                    ))}
                                </select>
                                <select
                                    className={inputClass}
                                    value={transfer.data.from_source_id}
                                    onChange={(e) => transfer.setData('from_source_id', Number(e.target.value))}
                                >
                                    {sources.map((source) => (
                                        <option key={source.id} value={source.id}>
                                            From {source.name}
                                        </option>
                                    ))}
                                </select>
                                <select
                                    className={inputClass}
                                    value={transfer.data.to_source_id}
                                    onChange={(e) => transfer.setData('to_source_id', Number(e.target.value))}
                                >
                                    {sources.map((source) => (
                                        <option key={source.id} value={source.id}>
                                            To {source.name}
                                        </option>
                                    ))}
                                </select>
                                <input
                                    type="number"
                                    min={1}
                                    className={inputClass}
                                    value={transfer.data.quantity}
                                    onChange={(e) => transfer.setData('quantity', Number(e.target.value))}
                                />
                                <button type="submit" disabled={transfer.processing} className={primaryButtonClass}>
                                    Transfer
                                </button>
                            </div>
                        </form>
                    )}
                </>
            )}
            {tab === 'movements' && (
                <>
                    <h3 className="mb-3 font-serif text-xl">Stock movements</h3>
                    <div className={`${cardClass} overflow-hidden`}>
                        <DataGrid
                            id="admin-inventory-movements"
                            rows={movements.data}
                            rowId={(movement) => movement.id}
                            emptyTitle="No movements yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'stock-movements.csv',
                                            movements.data.filter((movement) => ids.includes(movement.id)),
                                            [
                                                { label: 'ID', value: (movement) => movement.id },
                                                { label: 'When', value: (movement) => movement.created_at ?? '' },
                                                { label: 'Kind', value: (movement) => movement.kind },
                                                { label: 'Quantity', value: (movement) => movement.quantity },
                                                { label: 'Product ID', value: (movement) => movement.product_id ?? '' },
                                                { label: 'Variant ID', value: (movement) => movement.variant_id ?? '' },
                                                {
                                                    label: 'Source',
                                                    value: (movement) =>
                                                        sources.find(
                                                            (source) => source.id === movement.inventory_source_id,
                                                        )?.name ??
                                                        movement.inventory_source_id ??
                                                        '',
                                                },
                                                { label: 'Order ID', value: (movement) => movement.order_id ?? '' },
                                                { label: 'Reason', value: (movement) => movement.reason ?? '' },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'when',
                                    label: 'When',
                                    sortValue: (movement) => movement.created_at ?? '',
                                    render: (movement) => (
                                        <span className="text-[var(--color-muted)]">
                                            {formatDate(movement.created_at)}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'kind',
                                    label: 'Kind',
                                    sortValue: (movement) => movement.kind,
                                    render: (movement) => (
                                        <span className="capitalize">{movement.kind.replace('_', ' ')}</span>
                                    ),
                                },
                                {
                                    key: 'quantity',
                                    label: 'Quantity',
                                    sortValue: (movement) => movement.quantity,
                                    render: (movement) => movement.quantity,
                                },
                                {
                                    key: 'product',
                                    label: 'Product',
                                    hideOnMobile: true,
                                    render: (movement) =>
                                        `${movement.product_id ?? '—'}${movement.variant_id ? ` / variant ${movement.variant_id}` : ''}`,
                                },
                                {
                                    key: 'source',
                                    label: 'Source',
                                    hideOnMobile: true,
                                    render: (movement) =>
                                        sources.find((source) => source.id === movement.inventory_source_id)?.name ??
                                        movement.inventory_source_id ??
                                        '—',
                                },
                                {
                                    key: 'order',
                                    label: 'Order',
                                    hideOnMobile: true,
                                    render: (movement) => movement.order_id ?? '—',
                                },
                                {
                                    key: 'reason',
                                    label: 'Reason',
                                    hideOnMobile: true,
                                    render: (movement) => (
                                        <span className="text-[var(--color-muted)]">{movement.reason ?? ''}</span>
                                    ),
                                },
                            ]}
                        />
                        <Pagination paginator={movements} />
                    </div>
                </>
            )}
        </AdminLayout>
    );
}
