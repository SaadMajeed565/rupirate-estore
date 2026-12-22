import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Settings = {
    enabled: boolean;
    earn_points_per_100_cents: number;
    point_value_cents: number;
    min_redeem_points: number;
    max_redeem_percent: number;
    expiry_days: number;
};
type Group = { id: number; name: string; code: string; loyalty_multiplier_bp: number };
type Account = {
    id: number;
    name?: string | null;
    email?: string | null;
    points_balance: number;
    lifetime_earned: number;
    lifetime_redeemed: number;
};
type Transaction = {
    id: number;
    user_id: number;
    kind: string;
    points: number;
    balance_after: number;
    order_id?: number | null;
    note?: string | null;
    created_at?: string | null;
};

export default function AdminLoyalty({
    settings,
    groups,
    accounts,
    transactions,
}: {
    settings: Settings;
    groups: Group[];
    accounts: Account[];
    transactions: Transaction[];
}) {
    const form = useForm({
        enabled: settings.enabled,
        earn_points_per_100_cents: settings.earn_points_per_100_cents,
        point_value_cents: settings.point_value_cents,
        min_redeem_points: settings.min_redeem_points,
        max_redeem_percent: settings.max_redeem_percent,
        expiry_days: settings.expiry_days,
    });
    const [adjustEmail, setAdjustEmail] = useState('');
    const [adjustPoints, setAdjustPoints] = useState('');
    const [adjustNote, setAdjustNote] = useState('');
    const [multipliers, setMultipliers] = useState<Record<number, string>>({});

    const numberField = (
        label: string,
        key: 'earn_points_per_100_cents' | 'point_value_cents' | 'min_redeem_points' | 'max_redeem_percent' | 'expiry_days',
        hint: string,
    ) => (
        <label className="text-xs text-[var(--color-muted)]">
            {label}
            <input
                type="number"
                min={0}
                value={form.data[key]}
                onChange={(e) => form.setData(key, Number(e.target.value))}
                className={inputClass}
            />
            <span className="mt-1 block">{hint}</span>
        </label>
    );

    return (
        <AdminLayout title="Loyalty" active="extensions-loyalty">
            <Head title="Admin Loyalty" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Loyalty settings</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Stacking order: group price, tier price, catalog rules, cart rules, coupon, loyalty points, then
                    gift card.
                </p>
                <form
                    className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post('/admin/extensions/loyalty/settings', { preserveScroll: true });
                    }}
                >
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.enabled}
                            onChange={(e) => form.setData('enabled', e.target.checked)}
                            className="h-4 w-4 accent-[var(--color-moss)]"
                        />
                        Loyalty enabled
                    </label>
                    {numberField('Points per 1.00 spent', 'earn_points_per_100_cents', 'Earned on paid orders.')}
                    {numberField('Point value (cents)', 'point_value_cents', '1 = each point is worth 0.01.')}
                    {numberField('Minimum redeem (points)', 'min_redeem_points', 'Smallest redemption allowed.')}
                    {numberField('Max redeem (% of order)', 'max_redeem_percent', 'Cap against discounted subtotal.')}
                    {numberField('Expiry (days)', 'expiry_days', '0 = points never expire.')}
                    <button type="submit" className={`${primaryButtonClass} col-span-2 lg:col-span-3`}>
                        Save settings
                    </button>
                </form>
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Group earn multipliers</h2>
                    <ul className="mt-3 space-y-2">
                        {groups.map((group) => (
                            <li key={group.id} className="flex items-center justify-between gap-3 text-sm">
                                <span>
                                    {group.name} <span className="text-[var(--color-muted)]">({group.code})</span>
                                </span>
                                <span className="flex items-center gap-2">
                                    <input
                                        type="number"
                                        min={0}
                                        max={1000}
                                        value={multipliers[group.id] ?? String(group.loyalty_multiplier_bp / 100)}
                                        onChange={(e) =>
                                            setMultipliers((v) => ({ ...v, [group.id]: e.target.value }))
                                        }
                                        className="w-20 rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-sm"
                                    />
                                    <span className="text-[var(--color-muted)]">%</span>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(`/admin/extensions/loyalty/groups/${group.id}`, {
                                                multiplier_percent: Number(
                                                    multipliers[group.id] ?? group.loyalty_multiplier_bp / 100,
                                                ),
                                            }, { preserveScroll: true })
                                        }
                                        className="text-[var(--color-moss)] underline underline-offset-4"
                                    >
                                        Save
                                    </button>
                                </span>
                            </li>
                        ))}
                    </ul>
                </div>

                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Adjust points</h2>
                    <div className="mt-4 grid gap-3">
                        <input
                            type="email"
                            value={adjustEmail}
                            onChange={(e) => setAdjustEmail(e.target.value)}
                            placeholder="Customer email"
                            className={inputClass}
                        />
                        <input
                            type="number"
                            value={adjustPoints}
                            onChange={(e) => setAdjustPoints(e.target.value)}
                            placeholder="+/- points"
                            className={inputClass}
                        />
                        <input
                            value={adjustNote}
                            onChange={(e) => setAdjustNote(e.target.value)}
                            placeholder="Note (shown in their history)"
                            className={inputClass}
                        />
                        <button
                            type="button"
                            onClick={() =>
                                router.post('/admin/extensions/loyalty/adjust', {
                                    email: adjustEmail,
                                    points: Number(adjustPoints),
                                    note: adjustNote || null,
                                }, { preserveScroll: true })
                            }
                            className={primaryButtonClass}
                        >
                            Apply adjustment
                        </button>
                    </div>
                </div>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Balances</h2>
                </div>
                <ul>
                    {accounts.map((account) => (
                        <li
                            key={account.id}
                            className="flex flex-wrap justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0"
                        >
                            <span>
                                {account.name ?? account.email}{' '}
                                <span className="text-[var(--color-muted)]">{account.email}</span>
                            </span>
                            <span>
                                <span className="font-medium">{account.points_balance} pts</span>
                                <span className="text-[var(--color-muted)]">
                                    {' '}
                                    · earned {account.lifetime_earned} · redeemed {account.lifetime_redeemed}
                                </span>
                            </span>
                        </li>
                    ))}
                    {accounts.length === 0 && (
                        <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No loyalty accounts yet.</li>
                    )}
                </ul>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Recent activity</h2>
                </div>
                <ul>
                    {transactions.map((row) => (
                        <li
                            key={row.id}
                            className="flex flex-wrap justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0"
                        >
                            <span>
                                {row.kind} · customer #{row.user_id}
                                {row.order_id ? ` · order #${row.order_id}` : ''}
                                {row.note ? <span className="text-[var(--color-muted)]"> · {row.note}</span> : ''}
                            </span>
                            <span>
                                {row.points >= 0 ? '+' : ''}
                                {row.points} pts · balance {row.balance_after}
                            </span>
                        </li>
                    ))}
                    {transactions.length === 0 && (
                        <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No activity yet.</li>
                    )}
                </ul>
            </div>
        </AdminLayout>
    );
}
