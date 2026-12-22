import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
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
        <AdminLayout title="Gift cards" active="extensions-gift-cards">
            <Head title="Admin Gift Cards" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Issue a gift card</h2>
                <form
                    className="mt-4 grid grid-cols-2 gap-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        router.post('/admin/extensions/gift-cards', {
                            amount_cents: Math.round(Number(form.data.amount) * 100),
                            recipient_email: form.data.recipient_email || null,
                            recipient_name: form.data.recipient_name || null,
                            message: form.data.message || null,
                        }, { preserveScroll: true });
                    }}
                >
                    <label className="text-xs text-[var(--color-muted)]">
                        Amount
                        <input type="number" min={1} max={1000} step="1" value={form.data.amount} onChange={(e) => form.setData('amount', e.target.value)} className={inputClass} />
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Recipient email (optional)
                        <input type="email" value={form.data.recipient_email} onChange={(e) => form.setData('recipient_email', e.target.value)} className={inputClass} />
                    </label>
                    <input value={form.data.recipient_name} onChange={(e) => form.setData('recipient_name', e.target.value)} placeholder="Recipient name (optional)" className={inputClass} />
                    <input value={form.data.message} onChange={(e) => form.setData('message', e.target.value)} placeholder="Message (optional)" className={inputClass} />
                    <button type="submit" className={`${primaryButtonClass} col-span-2`}>
                        Issue gift card
                    </button>
                </form>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">All gift cards</h2>
                </div>
                <ul>
                    {giftCards.map((card) => (
                        <li key={card.id} className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0">
                            <span>
                                <span className="font-mono">{card.code}</span> · {formatMoney(card.balance_cents, card.currency)} of {formatMoney(card.initial_amount_cents, card.currency)} · {card.status}
                                {card.recipient_email ? ` · ${card.recipient_email}` : ''}
                                {card.expires_at ? ` · expires ${new Date(card.expires_at).toLocaleDateString()}` : ''}
                                {card.created_by_admin ? ' · issued by admin' : ''}
                            </span>
                            {card.status !== 'void' && (
                                <span className="flex items-center gap-2">
                                    <input
                                        type="number"
                                        step="1"
                                        placeholder="+/- amount"
                                        value={adjustments[card.id] ?? ''}
                                        onChange={(e) => setAdjustments((values) => ({ ...values, [card.id]: e.target.value }))}
                                        className="w-28 rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-sm"
                                    />
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(`/admin/extensions/gift-cards/${card.id}`, {
                                                action: 'adjust',
                                                amount_cents: Math.round(Number(adjustments[card.id] ?? 0) * 100),
                                            }, { preserveScroll: true })
                                        }
                                        className="text-[var(--color-moss)]"
                                    >
                                        Adjust
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => router.post(`/admin/extensions/gift-cards/${card.id}`, { action: 'void' }, { preserveScroll: true })}
                                        className="text-[var(--color-clay)]"
                                    >
                                        Void
                                    </button>
                                </span>
                            )}
                        </li>
                    ))}
                    {giftCards.length === 0 && <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No gift cards yet.</li>}
                </ul>
            </div>
        </AdminLayout>
    );
}
