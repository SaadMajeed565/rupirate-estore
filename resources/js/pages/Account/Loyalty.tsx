import { Head, Link } from '@inertiajs/react';
import AccountLayout from '../../layouts/AccountLayout';
import { formatMoney } from '../../lib/money';

type Account = {
    points_balance: number;
    lifetime_earned: number;
    lifetime_redeemed: number;
    expiring_soon: number;
};
type Settings = {
    enabled: boolean;
    earn_points_per_100_cents: number;
    point_value_cents: number;
    min_redeem_points: number;
    max_redeem_percent: number;
    expiry_days: number;
};
type Transaction = {
    id: number;
    kind: string;
    points: number;
    balance_after: number;
    order_id?: number | null;
    expires_at?: string | null;
    remaining_points: number;
    note?: string | null;
    created_at?: string | null;
};

const kindLabel: Record<string, string> = {
    earn: 'Earned',
    redeem: 'Redeemed',
    expire: 'Expired',
    adjust: 'Adjustment',
    reverse: 'Earn reversed',
    restore: 'Points restored',
};

export default function AccountLoyalty({
    account,
    settings,
    transactions,
}: {
    account: Account;
    settings: Settings;
    transactions: Transaction[];
}) {
    return (
        <AccountLayout title="Loyalty points" active="loyalty">
            <Head title="Loyalty points" />
            <div className="grid gap-6 sm:grid-cols-3">
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Balance</p>
                    <p className="mt-2 font-serif text-4xl tracking-tight">{account.points_balance} pts</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Worth {formatMoney(account.points_balance * settings.point_value_cents)} at checkout
                    </p>
                </div>
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Lifetime</p>
                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                        Earned {account.lifetime_earned} pts
                        <br />
                        Redeemed {account.lifetime_redeemed} pts
                    </p>
                </div>
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">How it works</p>
                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                        {settings.enabled
                            ? `Earn ${settings.earn_points_per_100_cents} pt per ${formatMoney(100)} on paid orders. Redeem from ${settings.min_redeem_points} pts, up to ${settings.max_redeem_percent}% of an order${settings.expiry_days > 0 ? `; points expire after ${settings.expiry_days} days` : ''}.`
                            : 'Loyalty points are currently paused.'}
                    </p>
                </div>
            </div>

            {account.expiring_soon > 0 && (
                <p className="mt-6 rounded-[2px] border border-[#e8dcc3] bg-[#fdf6e3] px-4 py-3 text-sm text-[#7a5b12]">
                    {account.expiring_soon} points expire within 30 days — redeem them at checkout before they lapse.
                </p>
            )}

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">History</h2>
                    <Link href="/products" className="text-sm text-[var(--color-moss)] underline underline-offset-4">
                        Shop and earn
                    </Link>
                </div>
                <ul>
                    {transactions.map((row) => (
                        <li
                            key={row.id}
                            className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3.5 text-sm first:border-t-0"
                        >
                            <span>
                                <span className="font-medium text-[var(--color-ink)]">
                                    {kindLabel[row.kind] ?? row.kind}
                                </span>
                                {row.note && <span className="text-[var(--color-muted)]"> · {row.note}</span>}
                                {row.expires_at && row.remaining_points > 0 && (
                                    <span className="text-[var(--color-muted)]">
                                        {' '}
                                        · {row.remaining_points} pts expire{' '}
                                        {new Date(row.expires_at).toLocaleDateString()}
                                    </span>
                                )}
                                {row.created_at && (
                                    <span className="block text-xs text-[var(--color-muted)]">
                                        {new Date(row.created_at).toLocaleString()}
                                    </span>
                                )}
                            </span>
                            <span className="text-right">
                                <span className={row.points >= 0 ? 'text-[var(--color-moss)]' : 'text-[var(--color-clay)]'}>
                                    {row.points >= 0 ? '+' : ''}
                                    {row.points} pts
                                </span>
                                <span className="block text-xs text-[var(--color-muted)]">
                                    Balance {row.balance_after}
                                </span>
                            </span>
                        </li>
                    ))}
                    {transactions.length === 0 && (
                        <li className="px-6 py-8 text-sm text-[var(--color-muted)]">
                            No points yet — they land here when an order is paid.
                        </li>
                    )}
                </ul>
            </div>
        </AccountLayout>
    );
}
