import { Head, router, useForm } from '@inertiajs/react';
import { formatDateShort } from '../../../lib/date';
import { useState } from 'react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';

type GiftCard = {
    id: number;
    code: string;
    initial_amount_cents: number;
    balance_cents: number;
    currency: string;
    status: string;
    recipient_email?: string | null;
    deliver_at?: string | null;
    delivered_at?: string | null;
    expires_at?: string | null;
    created_by_admin: boolean;
};

export default function AdminGiftCards({ giftCards }: { giftCards: GiftCard[] }) {
    const form = useForm({ amount: '50', recipient_email: '', recipient_name: '', message: '' });
    const [adjustments, setAdjustments] = useState<Record<number, string>>({});

    return (
        <AdminLayout title="Gift cards" active="gift-cards">
            <Head title="Admin Gift Cards" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Issue a gift card</h2>
                <form
                    className="mt-4 grid grid-cols-2 gap-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        router.post(
                            '/admin/extensions/gift-cards',
                            {
                                amount_cents: Math.round(Number(form.data.amount) * 100),
                                recipient_email: form.data.recipient_email || null,
                                recipient_name: form.data.recipient_name || null,
                                message: form.data.message || null,
                            },
                            { preserveScroll: true },
                        );
                    }}
                >
                    <label className="text-xs text-[var(--color-muted)]">
                        Amount
                        <input
                            type="number"
                            min={1}
                            max={1000}
                            step="1"
                            value={form.data.amount}
                            onChange={(e) => form.setData('amount', e.target.value)}
                            className={inputClass}
                        />
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Recipient email (optional)
                        <input
                            type="email"
                            value={form.data.recipient_email}
                            onChange={(e) => form.setData('recipient_email', e.target.value)}
                            className={inputClass}
                        />
                    </label>
                    <input
                        value={form.data.recipient_name}
                        onChange={(e) => form.setData('recipient_name', e.target.value)}
                        placeholder="Recipient name (optional)"
                        className={inputClass}
                    />
                    <input
                        value={form.data.message}
                        onChange={(e) => form.setData('message', e.target.value)}
                        placeholder="Message (optional)"
                        className={inputClass}
                    />
                    <button type="submit" className={`${primaryButtonClass} col-span-2`}>
                        Issue gift card
                    </button>
                </form>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">All gift cards</h2>
                </div>
                <DataGrid
                    id="admin-extensions-gift-cards"
                    rows={giftCards}
                    rowId={(card) => card.id}
                    pageSize={15}
                    searchText={(c) => `${c.code} ${c.status} ${c.recipient_email ?? ''}`}
                    searchPlaceholder="Search gift cards..."
                    emptyTitle="No gift cards yet"
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'gift-cards.csv',
                                    giftCards.filter((c) => ids.includes(c.id)),
                                    [
                                        { label: 'Code', value: (c) => c.code },
                                        { label: 'Balance', value: (c) => (c.balance_cents / 100).toFixed(2) },
                                        {
                                            label: 'Initial amount',
                                            value: (c) => (c.initial_amount_cents / 100).toFixed(2),
                                        },
                                        { label: 'Currency', value: (c) => c.currency },
                                        { label: 'Status', value: (c) => c.status },
                                        { label: 'Recipient email', value: (c) => c.recipient_email ?? '' },
                                        { label: 'Expires', value: (c) => c.expires_at ?? '' },
                                        { label: 'Issued by admin', value: (c) => (c.created_by_admin ? 'yes' : 'no') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'code',
                            label: 'Code',
                            sortValue: (c) => c.code,
                            render: (c) => <span className="font-mono">{c.code}</span>,
                        },
                        {
                            key: 'balance',
                            label: 'Balance',
                            sortValue: (c) => c.balance_cents,
                            render: (c) => (
                                <span>
                                    {formatMoney(c.balance_cents, c.currency)}{' '}
                                    <span className="text-[var(--color-muted)]">
                                        of {formatMoney(c.initial_amount_cents, c.currency)}
                                    </span>
                                </span>
                            ),
                        },
                        { key: 'status', label: 'Status', sortValue: (c) => c.status, render: (c) => c.status },
                        {
                            key: 'recipient',
                            label: 'Recipient',
                            hideOnMobile: true,
                            sortValue: (c) => c.recipient_email ?? '',
                            render: (c) => (
                                <span className="text-[var(--color-muted)]">{c.recipient_email ?? '—'}</span>
                            ),
                        },
                        {
                            key: 'expires',
                            label: 'Expires',
                            hideOnMobile: true,
                            sortValue: (c) => c.expires_at ?? '',
                            render: (c) => (
                                <span className="text-[var(--color-muted)]">
                                    {formatDateShort(c.expires_at)}
                                    {c.created_by_admin ? ' · issued by admin' : ''}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (card) =>
                                card.status !== 'void' ? (
                                    <span className="flex items-center justify-end gap-2">
                                        <input
                                            type="number"
                                            step="1"
                                            placeholder="+/- amount"
                                            value={adjustments[card.id] ?? ''}
                                            onChange={(e) =>
                                                setAdjustments((values) => ({ ...values, [card.id]: e.target.value }))
                                            }
                                            className="w-28 rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-sm"
                                        />
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(
                                                    `/admin/extensions/gift-cards/${card.id}`,
                                                    {
                                                        action: 'adjust',
                                                        amount_cents: Math.round(
                                                            Number(adjustments[card.id] ?? 0) * 100,
                                                        ),
                                                    },
                                                    { preserveScroll: true },
                                                )
                                            }
                                            className="text-[var(--color-moss)]"
                                        >
                                            Adjust
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(
                                                    `/admin/extensions/gift-cards/${card.id}`,
                                                    { action: 'void' },
                                                    { preserveScroll: true },
                                                )
                                            }
                                            className="text-[var(--color-clay)]"
                                        >
                                            Void
                                        </button>
                                    </span>
                                ) : null,
                        },
                    ]}
                />
            </div>
        </AdminLayout>
    );
}
