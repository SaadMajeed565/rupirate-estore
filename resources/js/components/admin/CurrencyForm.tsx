import { Link, useForm } from '@inertiajs/react';
import type { StoreCurrency } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

export default function CurrencyForm({ currency, onCancel }: { currency?: StoreCurrency; onCancel?: () => void }) {
    const isEdit = Boolean(currency);
    const form = useForm({
        code: currency?.code ?? '',
        name: currency?.name ?? '',
        symbol: currency?.symbol ?? '',
        exchange_rate: currency?.exchange_rate ?? '1',
        is_base: currency?.is_base ?? false,
        is_active: currency?.is_active ?? true,
        position: currency?.position ?? 0,
    });
    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && currency)
            form.post(`/admin/currencies/${currency.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/currencies', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Currency details"
                description="Prices are stored in the base currency. The exchange rate is display units per 1 base unit (e.g. 278.5 PKR per 1 USD); display prices round half-up to the minor unit."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Code" required error={form.errors.code} hint="ISO 4217, e.g. USD, EUR, PKR">
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value.toUpperCase())}
                            maxLength={3}
                            className={`${inputClass} font-mono uppercase`}
                            placeholder="EUR"
                        />
                    </FormField>
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Euro"
                        />
                    </FormField>
                    <FormField label="Symbol" required error={form.errors.symbol}>
                        <input
                            value={form.data.symbol}
                            onChange={(e) => form.setData('symbol', e.target.value)}
                            className={inputClass}
                            placeholder="€"
                        />
                    </FormField>
                    <FormField
                        label="Exchange rate vs base"
                        required
                        error={form.errors.exchange_rate}
                        hint={form.data.is_base ? 'Base currency rate is always 1.' : 'Decimal, e.g. 0.92'}
                    >
                        <input
                            value={form.data.is_base ? '1' : form.data.exchange_rate}
                            disabled={form.data.is_base}
                            onChange={(e) => form.setData('exchange_rate', e.target.value)}
                            className={inputClass}
                            placeholder="0.92"
                        />
                    </FormField>
                    <FormField label="Position" error={form.errors.position}>
                        <input
                            type="number"
                            value={form.data.position}
                            onChange={(e) => form.setData('position', Number(e.target.value))}
                            className={inputClass}
                        />
                    </FormField>
                    <div className="flex items-end gap-6 pb-2">
                        <label className="flex items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.is_base}
                                onChange={(e) => form.setData('is_base', e.target.checked)}
                            />{' '}
                            Base currency
                        </label>
                        <label className="flex items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.is_active}
                                onChange={(e) => form.setData('is_active', e.target.checked)}
                            />{' '}
                            Active
                        </label>
                    </div>
                </div>
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save currency' : 'Create currency'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/markets?tab=currencies" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
