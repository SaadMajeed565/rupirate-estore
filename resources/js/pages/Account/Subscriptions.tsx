import { Link, router } from '@inertiajs/react';
import { formatDateShort } from '../../lib/date';
import { formatMoney } from '../../lib/money';

type Subscription = {
    id: number;
    product_name: string;
    plan_name?: string | null;
    interval_label?: string | null;
    status: string;
    quantity: number;
    unit_price_cents: number;
    currency: string;
    payment_method_code?: string | null;
    next_billing_at?: string | null;
    trial_ends_at?: string | null;
    skip_next: boolean;
    last_order_id?: number | null;
};

export function SubscriptionsSection({ subscriptions }: { subscriptions: Subscription[] }) {
    function act(id: number, action: string) {
        router.post(`/account/subscriptions/${id}`, { action }, { preserveScroll: true });
    }

    return (
        <>
            {subscriptions.length === 0 ? (
                <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-8 py-16 text-center">
                    <p className="font-serif text-3xl tracking-tight">No subscriptions yet.</p>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Products with a subscription plan can be renewed automatically.
                    </p>
                    <Link
                        href="/products"
                        className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white"
                    >
                        Start shopping
                    </Link>
                </div>
            ) : (
                <div className="space-y-4">
                    {subscriptions.map((subscription) => (
                        <div
                            key={subscription.id}
                            className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5"
                        >
                            <div className="flex flex-wrap items-start justify-between gap-4">
                                <div>
                                    <p className="font-medium text-[var(--color-ink)]">{subscription.product_name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                        {subscription.plan_name} · {subscription.interval_label} ·{' '}
                                        {formatMoney(
                                            subscription.unit_price_cents * subscription.quantity,
                                            subscription.currency,
                                        )}{' '}
                                        per renewal · {subscription.status}
                                        {subscription.skip_next ? ' · next renewal skipped' : ''}
                                    </p>
                                    {subscription.next_billing_at && subscription.status !== 'cancelled' && (
                                        <p className="mt-1 text-xs text-[var(--color-muted)]">
                                            Next billing {formatDateShort(subscription.next_billing_at)}
                                            {subscription.trial_ends_at
                                                ? ` · trial ends ${formatDateShort(subscription.trial_ends_at)}`
                                                : ''}
                                        </p>
                                    )}
                                    {subscription.status === 'past_due' && (
                                        <p className="mt-1 text-xs text-[var(--color-clay)]">
                                            Your renewal is awaiting payment — please pay the renewal order from My
                                            orders.
                                        </p>
                                    )}
                                </div>
                                <div className="flex flex-wrap gap-2">
                                    {(subscription.status === 'active' || subscription.status === 'trialing') && (
                                        <>
                                            <button
                                                type="button"
                                                onClick={() => act(subscription.id, 'skip')}
                                                className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm hover:border-[var(--color-ink)]"
                                            >
                                                {subscription.skip_next ? 'Undo skip' : 'Skip next'}
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => act(subscription.id, 'pause')}
                                                className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm hover:border-[var(--color-ink)]"
                                            >
                                                Pause
                                            </button>
                                        </>
                                    )}
                                    {subscription.status === 'paused' && (
                                        <button
                                            type="button"
                                            onClick={() => act(subscription.id, 'resume')}
                                            className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm hover:border-[var(--color-ink)]"
                                        >
                                            Resume
                                        </button>
                                    )}
                                    {subscription.status !== 'cancelled' && (
                                        <button
                                            type="button"
                                            onClick={() => act(subscription.id, 'cancel')}
                                            className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm hover:border-[var(--color-clay)] hover:text-[var(--color-clay)]"
                                        >
                                            Cancel
                                        </button>
                                    )}
                                </div>
                            </div>
                        </div>
                    ))}
                </div>
            )}
        </>
    );
}
