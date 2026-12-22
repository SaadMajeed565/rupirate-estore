import { Link } from '@inertiajs/react';
import type { Dispatch, SetStateAction } from 'react';
import { formatMoney } from '../../lib/money';
import type { BookingDay, ComponentEntry, SubscriptionPlan } from './productTypes';

export function GroupedOptions({
    components,
    groupedQuantities,
    setGroupedQuantities,
    currency,
    exchangeRate,
}: {
    components: ComponentEntry[];
    groupedQuantities: Record<number, number>;
    setGroupedQuantities: Dispatch<SetStateAction<Record<number, number>>>;
    currency: string;
    exchangeRate: number;
}) {
    return (
        <div className="mt-8 space-y-3">
            <p className="text-sm font-medium text-[var(--color-ink)]">Choose your items</p>
            {components.length === 0 && (
                <p className="text-sm text-[var(--color-clay)]">No items are available right now.</p>
            )}
            {components.map((component) => (
                <div
                    key={component.id}
                    className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-surface px-4 py-3"
                >
                    <div>
                        <Link
                            href={`/products/${component.product.slug}`}
                            className="text-sm font-medium hover:text-[var(--color-moss)]"
                        >
                            {component.product.name}
                        </Link>
                        <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                            {formatMoney(component.product.price_cents, currency, exchangeRate)}
                            {component.product.stock > 0 ? ' · In stock' : ' · Out of stock'}
                        </p>
                    </div>
                    <input
                        type="number"
                        min={0}
                        max={component.product.stock}
                        value={groupedQuantities[component.product.id] ?? 0}
                        onChange={(e) =>
                            setGroupedQuantities((quantities) => ({
                                ...quantities,
                                [component.product.id]: Math.max(0, Number(e.target.value) || 0),
                            }))
                        }
                        className="w-20 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2 text-sm"
                        aria-label={`Quantity for ${component.product.name}`}
                    />
                </div>
            ))}
        </div>
    );
}

export function BundleContents({ components }: { components: ComponentEntry[] }) {
    return (
        <div className="mt-8">
            <p className="text-sm font-medium text-[var(--color-ink)]">What's included</p>
            <ul className="mt-3 space-y-2 text-sm text-[var(--color-muted)]">
                {components.map((component) => (
                    <li
                        key={component.id}
                        className="flex justify-between gap-4 border-b border-[var(--color-line)] pb-2"
                    >
                        <Link href={`/products/${component.product.slug}`} className="hover:text-[var(--color-moss)]">
                            {component.product.name}
                        </Link>
                        <span>× {component.quantity}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}

export function DownloadableContents({ downloadNames }: { downloadNames: string[] }) {
    return (
        <div className="mt-8">
            <p className="text-sm font-medium text-[var(--color-ink)]">Instant delivery</p>
            <ul className="mt-3 space-y-2 text-sm text-[var(--color-muted)]">
                {downloadNames.map((name) => (
                    <li key={name} className="border-b border-[var(--color-line)] pb-2">
                        {name}
                    </li>
                ))}
            </ul>
            <p className="mt-3 text-xs text-[var(--color-muted)]">
                Files appear under My downloads in your account after payment.
            </p>
        </div>
    );
}

export function BookingSlotPicker({
    bookingDays,
    selectedSlot,
    setSelectedSlot,
    selectedSlotLabel,
}: {
    bookingDays: BookingDay[];
    selectedSlot: string;
    setSelectedSlot: (slot: string) => void;
    selectedSlotLabel: string | null;
}) {
    return (
        <div className="mt-8">
            <p className="text-sm font-medium text-[var(--color-ink)]">Choose a date and time</p>
            {bookingDays.length === 0 ? (
                <p className="mt-3 text-sm text-[var(--color-clay)]">No slots are available right now.</p>
            ) : (
                <div className="mt-4 space-y-5">
                    {bookingDays.map((day) => (
                        <div key={day.date}>
                            <p className="flex items-baseline gap-2 text-sm">
                                <span className="font-medium text-[var(--color-ink)]">{day.label}</span>
                                <span className="text-xs text-[var(--color-muted)]">
                                    {new Date(`${day.date}T00:00:00`).toLocaleDateString(undefined, {
                                        month: 'short',
                                        day: 'numeric',
                                    })}
                                </span>
                            </p>
                            <div className="mt-2 flex flex-wrap gap-2" role="group" aria-label={day.label}>
                                {day.slots.map((slot) => {
                                    const key = `${slot.date}|${slot.start_time}`;
                                    const selected = selectedSlot === key;
                                    return (
                                        <button
                                            key={key}
                                            type="button"
                                            disabled={slot.remaining <= 0}
                                            aria-pressed={selected}
                                            onClick={() => setSelectedSlot(key)}
                                            className={`rounded-full border px-4 py-2 text-sm transition disabled:cursor-not-allowed disabled:opacity-40 ${selected ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white' : 'border-[var(--color-line)] bg-surface text-[var(--color-ink)] hover:border-[var(--color-ink)]'}`}
                                        >
                                            {slot.start_time}–{slot.end_time}
                                            {slot.remaining > 0
                                                ? slot.remaining <= 3
                                                    ? ` · ${slot.remaining} left`
                                                    : ''
                                                : ' · Full'}
                                        </button>
                                    );
                                })}
                            </div>
                        </div>
                    ))}
                    {selectedSlotLabel && (
                        <p className="inline-flex items-center gap-1.5 text-sm text-[var(--color-muted)]">
                            <span className="h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                            Selected: {selectedSlotLabel}
                        </p>
                    )}
                </div>
            )}
        </div>
    );
}

export function GiftCardOptions({
    giftAmount,
    setGiftAmount,
    giftEmail,
    setGiftEmail,
    giftName,
    setGiftName,
    giftMessage,
    setGiftMessage,
    giftDate,
    setGiftDate,
}: {
    giftAmount: string;
    setGiftAmount: (value: string) => void;
    giftEmail: string;
    setGiftEmail: (value: string) => void;
    giftName: string;
    setGiftName: (value: string) => void;
    giftMessage: string;
    setGiftMessage: (value: string) => void;
    giftDate: string;
    setGiftDate: (value: string) => void;
}) {
    return (
        <div className="mt-8 space-y-3">
            <p className="text-sm font-medium text-[var(--color-ink)]">Gift card details</p>
            <label className="block text-sm text-[var(--color-muted)]">
                Amount
                <input
                    type="number"
                    min="1"
                    max="1000"
                    step="1"
                    value={giftAmount}
                    onChange={(e) => setGiftAmount(e.target.value)}
                    className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm text-[var(--color-ink)]"
                />
            </label>
            <label className="block text-sm text-[var(--color-muted)]">
                Recipient email
                <input
                    type="email"
                    value={giftEmail}
                    onChange={(e) => setGiftEmail(e.target.value)}
                    className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm text-[var(--color-ink)]"
                />
            </label>
            <label className="block text-sm text-[var(--color-muted)]">
                Recipient name (optional)
                <input
                    type="text"
                    value={giftName}
                    onChange={(e) => setGiftName(e.target.value)}
                    className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm text-[var(--color-ink)]"
                />
            </label>
            <label className="block text-sm text-[var(--color-muted)]">
                Message (optional)
                <textarea
                    value={giftMessage}
                    onChange={(e) => setGiftMessage(e.target.value)}
                    className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm text-[var(--color-ink)]"
                    rows={2}
                />
            </label>
            <label className="block text-sm text-[var(--color-muted)]">
                Delivery date (optional)
                <input
                    type="date"
                    value={giftDate}
                    onChange={(e) => setGiftDate(e.target.value)}
                    className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm text-[var(--color-ink)]"
                />
            </label>
        </div>
    );
}

export function SubscriptionOptions({
    subscriptionPlans,
    selectedPlanId,
    setSelectedPlanId,
    displayPrice,
    currency,
    exchangeRate,
    signedIn,
}: {
    subscriptionPlans: SubscriptionPlan[];
    selectedPlanId: number | null;
    setSelectedPlanId: (id: number | null) => void;
    displayPrice: number;
    currency: string;
    exchangeRate: number;
    signedIn: boolean;
}) {
    return (
        <div className="mt-8">
            <p className="text-sm font-medium text-[var(--color-ink)]">Purchase options</p>
            <div className="mt-3 space-y-2">
                <label className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-surface px-4 py-3 text-sm">
                    <span className="flex items-center gap-2">
                        <input
                            type="radio"
                            name="purchase-option"
                            checked={selectedPlanId === null}
                            onChange={() => setSelectedPlanId(null)}
                        />
                        One-time purchase
                    </span>
                    <span>{formatMoney(displayPrice, currency, exchangeRate)}</span>
                </label>
                {subscriptionPlans.map((plan) => (
                    <label
                        key={plan.id}
                        className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-surface px-4 py-3 text-sm"
                    >
                        <span className="flex items-center gap-2">
                            <input
                                type="radio"
                                name="purchase-option"
                                checked={selectedPlanId === plan.id}
                                onChange={() => setSelectedPlanId(plan.id)}
                            />
                            {plan.name} · {plan.interval_label}
                            {plan.trial_days > 0 ? ` · ${plan.trial_days}-day free trial` : ''}
                            {plan.discount_basis_points > 0 ? ` · save ${plan.discount_basis_points / 100}%` : ''}
                        </span>
                        <span>{formatMoney(plan.price_cents, currency, exchangeRate)}</span>
                    </label>
                ))}
            </div>
            {!signedIn && <p className="mt-2 text-xs text-[var(--color-muted)]">Sign in to start a subscription.</p>}
        </div>
    );
}
