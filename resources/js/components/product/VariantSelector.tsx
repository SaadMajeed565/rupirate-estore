import { formatMoney } from '../../lib/money';
import type { ProductVariant } from '../../types';
import type { AxisValueState, VariantAxis } from './productTypes';

export function VariantSelector({
    selectedVariant,
    availableVariants,
    hasAxes,
    variantAxes,
    selectedOptions,
    axisValueLabel,
    axisValueState,
    selectAxisValue,
    selectVariant,
    selectedVariantId,
    allowsBackorders,
    currency,
    exchangeRate,
}: {
    selectedVariant: ProductVariant | null;
    availableVariants: ProductVariant[];
    hasAxes: boolean;
    variantAxes: VariantAxis[];
    selectedOptions: Record<string, string>;
    axisValueLabel: (value: string) => string;
    axisValueState: (axisKey: string, value: string) => AxisValueState;
    selectAxisValue: (axisKey: string, value: string) => void;
    selectVariant: (variant: ProductVariant) => void;
    selectedVariantId: number | null;
    allowsBackorders: boolean;
    currency: string;
    exchangeRate: number;
}) {
    return (
        <div className="mt-8">
            <p className="text-sm font-medium text-[var(--color-ink)]">
                Choose an option{selectedVariant ? `: ${selectedVariant.name}` : ''}
            </p>
            {availableVariants.length === 0 ? (
                <p className="mt-3 text-sm text-[var(--color-clay)]">No options are available right now.</p>
            ) : hasAxes ? (
                <div className="mt-4 space-y-5">
                    {variantAxes.map((axis) => (
                        <div key={axis.key}>
                            <p className="text-sm text-[var(--color-muted)]">
                                {axis.label}
                                {selectedOptions[axis.key] && (
                                    <span className="font-medium text-[var(--color-ink)]">
                                        {': '}
                                        {axisValueLabel(selectedOptions[axis.key])}
                                    </span>
                                )}
                            </p>
                            <div className="mt-2 flex flex-wrap gap-2" role="group" aria-label={axis.label}>
                                {axis.values.map((value) => {
                                    const state = axisValueState(axis.key, value);
                                    return (
                                        <button
                                            key={value}
                                            type="button"
                                            disabled={state === 'unavailable'}
                                            aria-pressed={state === 'selected'}
                                            onClick={() => selectAxisValue(axis.key, value)}
                                            className={`rounded-full border px-4 py-2 text-sm transition disabled:cursor-not-allowed disabled:opacity-40 disabled:line-through ${
                                                state === 'selected'
                                                    ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white'
                                                    : 'border-[var(--color-line)] bg-surface text-[var(--color-ink)] hover:border-[var(--color-ink)]'
                                            }`}
                                        >
                                            {axisValueLabel(value)}
                                        </button>
                                    );
                                })}
                            </div>
                        </div>
                    ))}
                    {selectedVariant && (
                        <p className="text-sm text-[var(--color-muted)]">
                            {selectedVariant.name} · {formatMoney(selectedVariant.price_cents, currency, exchangeRate)}
                            {selectedVariant.stock <= 0
                                ? allowsBackorders
                                    ? ' · Available on backorder'
                                    : ' · Out of stock'
                                : ''}
                        </p>
                    )}
                </div>
            ) : (
                <div className="mt-3 flex flex-wrap gap-2">
                    {availableVariants.map((variant) => {
                        const selected = variant.id === selectedVariantId;
                        const unavailable = variant.stock <= 0 && !allowsBackorders;
                        return (
                            <button
                                key={variant.id}
                                type="button"
                                disabled={unavailable}
                                onClick={() => selectVariant(variant)}
                                aria-pressed={selected}
                                className={`rounded-full border px-4 py-2 text-sm transition disabled:cursor-not-allowed disabled:opacity-40 ${
                                    selected
                                        ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white'
                                        : 'border-[var(--color-line)] bg-surface text-[var(--color-ink)] hover:border-[var(--color-ink)]'
                                }`}
                            >
                                {variant.name} · {formatMoney(variant.price_cents, currency, exchangeRate)}
                                {variant.stock <= 0 ? (allowsBackorders ? ' · Backorder' : ' · Out of stock') : ''}
                            </button>
                        );
                    })}
                </div>
            )}
        </div>
    );
}
