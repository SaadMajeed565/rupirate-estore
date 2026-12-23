import { Link, useForm } from '@inertiajs/react';
import type { TaxCategory, TaxRate } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

type RateRow = { name: string; percent: string; country: string; state: string; postcode: string; is_active: boolean };
const emptyRate: RateRow = { name: '', percent: '', country: '', state: '', postcode: '', is_active: true };

export default function TaxForm({
    taxCategory,
    rates = [],
    onCancel,
}: {
    taxCategory?: TaxCategory;
    rates?: TaxRate[];
    onCancel?: () => void;
}) {
    const isEdit = Boolean(taxCategory);
    const form = useForm({
        name: taxCategory?.name ?? '',
        code: taxCategory?.code ?? '',
        description: taxCategory?.description ?? '',
        rates: (rates.length
            ? rates.map((r) => ({
                  name: r.name,
                  percent: (r.percent_basis_points / 100).toString(),
                  country: r.country ?? '',
                  state: r.state ?? '',
                  postcode: r.postcode ?? '',
                  is_active: r.is_active ?? true,
              }))
            : [emptyRate]) as RateRow[],
    });
    function setRate(index: number, patch: Partial<RateRow>) {
        form.setData(
            'rates',
            form.data.rates.map((r, i) => (i === index ? { ...r, ...patch } : r)),
        );
    }
    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && taxCategory)
            form.post(`/admin/tax/${taxCategory.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/tax', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Tax category"
                description="Assign this category to products. The most specific matching rate (country, then state, then postcode) applies at checkout."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Standard"
                        />
                    </FormField>
                    <FormField label="Code" required error={form.errors.code}>
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="standard"
                        />
                    </FormField>
                    <FormField label="Description" error={form.errors.description} className="sm:col-span-2">
                        <input
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                            className={inputClass}
                        />
                    </FormField>
                </div>
            </FormSection>
            <FormSection
                title="Rates"
                description="Leave country/state/postcode blank to match everywhere. Blank rows are dropped."
            >
                <div className="space-y-4">
                    {form.data.rates.map((rate, index) => (
                        <div key={index} className="grid gap-3 sm:grid-cols-[1fr_110px_110px_110px_110px_auto]">
                            <input
                                value={rate.name}
                                onChange={(e) => setRate(index, { name: e.target.value })}
                                className={inputClass}
                                placeholder="VAT"
                                aria-label="Rate name"
                            />
                            <input
                                value={rate.percent}
                                onChange={(e) => setRate(index, { percent: e.target.value })}
                                className={inputClass}
                                placeholder="8.25 %"
                                aria-label="Percent"
                            />
                            <input
                                value={rate.country}
                                onChange={(e) => setRate(index, { country: e.target.value.toUpperCase() })}
                                className={inputClass}
                                placeholder="Country"
                                aria-label="Country"
                            />
                            <input
                                value={rate.state}
                                onChange={(e) => setRate(index, { state: e.target.value })}
                                className={inputClass}
                                placeholder="State"
                                aria-label="State"
                            />
                            <input
                                value={rate.postcode}
                                onChange={(e) => setRate(index, { postcode: e.target.value })}
                                className={inputClass}
                                placeholder="Postcode"
                                aria-label="Postcode"
                            />
                            <button
                                type="button"
                                className={secondaryButtonClass}
                                onClick={() =>
                                    form.setData(
                                        'rates',
                                        form.data.rates.filter((_, i) => i !== index),
                                    )
                                }
                            >
                                Remove
                            </button>
                        </div>
                    ))}
                    <button
                        type="button"
                        className={secondaryButtonClass}
                        onClick={() => form.setData('rates', [...form.data.rates, emptyRate])}
                    >
                        Add rate
                    </button>
                    {form.errors.rates && <p className="text-sm text-danger">{form.errors.rates}</p>}
                </div>
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save tax category' : 'Create tax category'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/tax" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
