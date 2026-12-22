import type { InertiaFormProps } from '@inertiajs/react';

export type CheckoutItem = {
    id: number;
    name: string;
    variant_id?: number | null;
    variant_name?: string | null;
    quantity: number;
    unit_price_cents: number;
    line_total_cents: number;
};

export type SavedAddress = {
    id: number;
    label?: string | null;
    name: string;
    is_default_shipping?: boolean;
    is_default_billing?: boolean;
    phone?: string | null;
    line1: string;
    line2?: string | null;
    city: string;
    state?: string | null;
    postal_code: string;
    country: string;
};

export type CheckoutAccount = { name: string; email: string; phone?: string | null };

export type LoyaltyInfo = {
    enabled: boolean;
    balance: number;
    point_value_cents: number;
    min_redeem_points: number;
    max_redeem_percent: number;
    max_points: number;
    max_cents: number;
    earn_points_per_100_cents: number;
};

export type CompanyInfo = {
    id: number;
    name: string;
    role: string;
    credit_limit_cents: number;
    credit_available_cents: number;
    payment_terms_days: number;
    approval_threshold_cents?: number | null;
};

export type CheckoutFormData = {
    name: string;
    email: string;
    phone: string;
    use_saved_address: boolean;
    address_id: number | null;
    line1: string;
    line2: string;
    city: string;
    state: string;
    postal_code: string;
    country: string;
    save_address: boolean;
    payment_method: string;
    shipping_method: string;
    loyalty_points: number;
    purchase_order_number: string;
};

export type CheckoutForm = InertiaFormProps<CheckoutFormData>;
export type CheckoutErrors = Record<string, string | undefined>;
export type MoneyFn = (cents: number) => string;
export type SectionState = 'complete' | 'attention' | 'todo' | 'optional';
export type CheckoutStep = { id: string; label: string; state: SectionState };

export const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm text-[var(--color-ink)] transition focus:border-[var(--color-moss)]';
export const errorClass = 'mt-2 text-xs text-danger';
export const cardClass = 'scroll-mt-36 rounded-[2px] border border-[var(--color-line)] bg-surface p-6 sm:p-8';

export function formatAddressLine(a: SavedAddress): string {
    return [a.line1, a.line2, a.city, a.state, a.postal_code, a.country].filter(Boolean).join(', ');
}

export function SectionHeader({
    step,
    title,
    state,
    hint,
}: {
    step?: number;
    title: string;
    state: SectionState;
    hint?: string;
}) {
    const stateLabel =
        state === 'complete'
            ? 'Complete'
            : state === 'attention'
              ? 'Check fields'
              : state === 'optional'
                ? 'Optional'
                : 'To do';
    const dot =
        state === 'complete'
            ? 'bg-[var(--color-moss)]'
            : state === 'attention'
              ? 'bg-danger'
              : 'bg-[var(--color-muted)]/50';
    return (
        <div className="flex items-start justify-between gap-4">
            <div className="flex items-center gap-3">
                {step !== undefined && (
                    <span className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-[var(--color-line)] bg-[var(--color-paper)] text-sm font-medium">
                        {step}
                    </span>
                )}
                <div>
                    <h2 className="font-serif text-2xl leading-tight">{title}</h2>
                    {hint && <p className="mt-1 text-sm text-[var(--color-muted)]">{hint}</p>}
                </div>
            </div>
            <span className="mt-1 inline-flex shrink-0 items-center gap-1.5 text-xs font-medium text-[var(--color-muted)]">
                <span className={`h-2 w-2 rounded-full ${dot}`} aria-hidden="true" />
                {stateLabel}
            </span>
        </div>
    );
}
