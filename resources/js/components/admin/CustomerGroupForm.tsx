import { Link, useForm } from '@inertiajs/react';
import type { CustomerGroup, GroupPriceRule, Product } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

type Props = {
    group?: CustomerGroup;
    prices?: GroupPriceRule[];
    products: Pick<Product, 'id' | 'name' | 'slug' | 'price_cents'>[];
    onCancel?: () => void;
};

export default function CustomerGroupForm({ group, prices = [], products, onCancel }: Props) {
    const isEdit = Boolean(group);
    const form = useForm({
        name: group?.name ?? '',
        code: group?.code ?? '',
        description: group?.description ?? '',
        is_default: group?.is_default ?? false,
        position: group?.position ?? 0,
        prices: prices.map((rule) => ({
            product_id: rule.product_id,
            kind: rule.kind,
            percent_off: rule.percent_off,
            price_cents: rule.price_cents,
        })),
    });

    function setPrice(index: number, patch: Partial<GroupPriceRule>) {
        form.setData(
            'prices',
            form.data.prices.map((rule, i) => (i === index ? { ...rule, ...patch } : rule)),
        );
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && group) {
            form.post(`/admin/customer-groups/${group.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        } else {
            form.post('/admin/customer-groups', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        }
    }

    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Group details"
                description="Guests and customers without a group use the default group."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Wholesale"
                        />
                    </FormField>
                    <FormField
                        label="Code"
                        required
                        error={form.errors.code}
                        hint="Stable identifier, snapshotted on orders."
                    >
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="wholesale"
                        />
                    </FormField>
                    <FormField label="Description" error={form.errors.description}>
                        <input
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                            className={inputClass}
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
                </div>
                <label className="mt-5 flex items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        checked={form.data.is_default}
                        onChange={(e) => form.setData('is_default', e.target.checked)}
                    />
                    Default group (guests and unassigned customers)
                </label>
            </FormSection>

            <FormSection
                title="Group prices"
                description="Per-product rules for this group: a percent off the normal price, or a fixed price in cents. Products without a rule keep their normal price."
            >
                <div className="space-y-3">
                    {form.data.prices.map((rule, index) => (
                        <div key={index} className="grid gap-3 sm:grid-cols-[1fr_150px_150px_auto]">
                            <select
                                value={rule.product_id}
                                onChange={(e) => setPrice(index, { product_id: Number(e.target.value) })}
                                className={`${inputClass} bg-surface`}
                            >
                                <option value={0}>Choose product…</option>
                                {products.map((product) => (
                                    <option key={product.id} value={product.id}>
                                        {product.name}
                                    </option>
                                ))}
                            </select>
                            <select
                                value={rule.kind}
                                onChange={(e) => setPrice(index, { kind: e.target.value as GroupPriceRule['kind'] })}
                                className={`${inputClass} bg-surface`}
                            >
                                <option value="percent">Percent off</option>
                                <option value="fixed">Fixed price</option>
                            </select>
                            {rule.kind === 'percent' ? (
                                <input
                                    type="number"
                                    min={0}
                                    max={100}
                                    value={rule.percent_off}
                                    onChange={(e) => setPrice(index, { percent_off: Number(e.target.value) })}
                                    className={inputClass}
                                    aria-label="Percent off"
                                />
                            ) : (
                                <input
                                    type="number"
                                    min={0}
                                    value={rule.price_cents}
                                    onChange={(e) => setPrice(index, { price_cents: Number(e.target.value) })}
                                    className={inputClass}
                                    aria-label="Fixed price in cents"
                                />
                            )}
                            <button
                                type="button"
                                onClick={() =>
                                    form.setData(
                                        'prices',
                                        form.data.prices.filter((_, i) => i !== index),
                                    )
                                }
                                className={secondaryButtonClass}
                            >
                                Remove
                            </button>
                        </div>
                    ))}
                    <button
                        type="button"
                        onClick={() =>
                            form.setData('prices', [
                                ...form.data.prices,
                                { product_id: 0, kind: 'percent' as const, percent_off: 10, price_cents: 0 },
                            ])
                        }
                        className={secondaryButtonClass}
                    >
                        Add price rule
                    </button>
                </div>
            </FormSection>

            <div className="flex gap-2">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save group' : 'Create group'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/customer-groups" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
