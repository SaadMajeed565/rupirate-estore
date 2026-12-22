import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { Coupon } from '../../types';
import { formatMoney } from '../../lib/money';
import FormSection, {
    FormField,
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from './FormField';

function parseCents(value: string): number {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? Math.max(0, Math.round(parsed * 100)) : 0;
}

export default function CouponForm({ coupon }: { coupon?: Coupon }) {
    const isEdit = Boolean(coupon);
    const initialKind = (coupon?.kind ?? 'percent') as 'percent' | 'fixed';
    const form = useForm({
        code: coupon?.code ?? '',
        kind: initialKind,
        value: coupon?.value ?? 10,
        min_order_cents: coupon?.min_order_cents ?? 0,
        usage_limit: (coupon?.usage_limit ?? null) as number | null,
        is_active: coupon?.is_active ?? true,
    });
    const [valueInput, setValueInput] = useState(
        initialKind === 'percent' ? String(coupon?.value ?? 10) : ((coupon?.value ?? 1000) / 100).toFixed(2),
    );
    const [minOrderInput, setMinOrderInput] = useState(((coupon?.min_order_cents ?? 0) / 100).toFixed(2));

    function onKindChange(kind: 'percent' | 'fixed') {
        form.setData('kind', kind);
        if (kind === 'percent') {
            setValueInput('10');
            form.setData('value', 10);
        } else {
            setValueInput('10.00');
            form.setData('value', 1000);
        }
    }

    function onValueChange(value: string) {
        setValueInput(value);
        if (form.data.kind === 'percent') {
            const parsed = Number.parseFloat(value);
            form.setData('value', Number.isFinite(parsed) ? Math.max(0, Math.round(parsed)) : 0);
        } else {
            form.setData('value', parseCents(value));
        }
    }

    function onMinOrderChange(value: string) {
        setMinOrderInput(value);
        form.setData('min_order_cents', parseCents(value));
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && coupon) {
            form.post(`/admin/coupons/${coupon.id}`);
        } else {
            form.post('/admin/coupons');
        }
    }

    const discountLabel = form.data.kind === 'percent' ? `${form.data.value}%` : formatMoney(form.data.value);
    const usageLabel =
        form.data.usage_limit != null
            ? `${coupon?.used_count ?? 0} of ${form.data.usage_limit} used`
            : 'No usage limit';

    return (
        <form onSubmit={submit} className="space-y-6">
            <div className="grid gap-6 xl:grid-cols-[1.2fr_0.8fr]">
                <FormSection title="Coupon details" description="Define the discount and when it can be redeemed.">
                    <div className="grid gap-5">
                        <FormField
                            label="Coupon code"
                            required
                            error={form.errors.code}
                            hint="Customers enter this at checkout. Uppercase letters and numbers work best."
                        >
                            <input
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value.toUpperCase())}
                                className={`${inputClass} font-mono tracking-wide uppercase`}
                                placeholder="SAVE10"
                            />
                        </FormField>
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Discount type" required error={form.errors.kind}>
                                <select
                                    value={form.data.kind}
                                    onChange={(e) => onKindChange(e.target.value as 'percent' | 'fixed')}
                                    className={selectClass}
                                >
                                    <option value="percent">Percentage off</option>
                                    <option value="fixed">Fixed amount off</option>
                                </select>
                            </FormField>
                            <FormField
                                label={form.data.kind === 'percent' ? 'Percentage (1–100)' : 'Amount'}
                                required
                                error={form.errors.value}
                                hint={
                                    form.data.kind === 'percent'
                                        ? 'Enter a whole number between 1 and 100.'
                                        : 'Discount applied to the order subtotal.'
                                }
                            >
                                <div className="relative">
                                    <input
                                        inputMode="decimal"
                                        value={valueInput}
                                        onChange={(e) => onValueChange(e.target.value)}
                                        className={inputClass}
                                        placeholder={form.data.kind === 'percent' ? '10' : '10.00'}
                                    />
                                    <span className="pointer-events-none absolute top-1/2 right-4 -translate-y-1/2 text-xs text-[var(--color-muted)]">
                                        {form.data.kind === 'percent' ? '%' : 'off'}
                                    </span>
                                </div>
                            </FormField>
                        </div>
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField
                                label="Minimum order"
                                error={form.errors.min_order_cents}
                                hint="Leave at 0.00 for no minimum."
                            >
                                <input
                                    inputMode="decimal"
                                    value={minOrderInput}
                                    onChange={(e) => onMinOrderChange(e.target.value)}
                                    className={inputClass}
                                    placeholder="0.00"
                                />
                            </FormField>
                            <FormField
                                label="Usage limit"
                                error={form.errors.usage_limit}
                                hint="Leave empty for unlimited uses."
                            >
                                <input
                                    type="number"
                                    min={1}
                                    value={form.data.usage_limit ?? ''}
                                    onChange={(e) =>
                                        form.setData(
                                            'usage_limit',
                                            e.target.value === '' ? null : Number(e.target.value),
                                        )
                                    }
                                    className={inputClass}
                                    placeholder="Unlimited"
                                />
                            </FormField>
                        </div>
                    </div>
                </FormSection>

                <div className="space-y-6">
                    <FormSection title="Summary" description="What customers will see at checkout.">
                        <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-[var(--color-paper)] p-5">
                            <p className="font-mono text-sm font-medium tracking-wide text-[var(--color-moss)]">
                                {form.data.code || 'COUPON'}
                            </p>
                            <p className="mt-2 font-serif text-3xl tracking-tight">{discountLabel} off</p>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                {form.data.min_order_cents > 0
                                    ? `On orders of ${formatMoney(form.data.min_order_cents)} or more.`
                                    : 'No minimum order value.'}
                            </p>
                            <p className="mt-3 text-xs text-[var(--color-muted)]">{usageLabel}</p>
                        </div>
                    </FormSection>

                    <FormSection title="Availability">
                        <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm">
                            <input
                                type="checkbox"
                                className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                checked={form.data.is_active}
                                onChange={(e) => form.setData('is_active', e.target.checked)}
                            />
                            <span>
                                <span className="block font-medium">Active</span>
                                <span className="mt-0.5 block text-xs text-[var(--color-muted)]">
                                    Customers can apply this coupon at checkout.
                                </span>
                            </span>
                        </label>
                    </FormSection>
                </div>
            </div>

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                <Link href="/admin/promotions?tab=coupons" className={secondaryButtonClass}>
                    Cancel
                </Link>
                <div className="flex flex-wrap items-center justify-end gap-3">
                    {form.hasErrors && <p className="text-xs text-danger">Please fix the highlighted fields.</p>}
                    <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                        {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create coupon'}
                    </button>
                </div>
            </div>
        </form>
    );
}
