import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { ShippingMethod, ShippingRateTier, ShippingZone } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass, selectClass } from './FormField';

function centsToInput(cents?: number | null): string {
    return cents == null ? '' : (cents / 100).toFixed(2);
}
function parseCents(value: string): number {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? Math.max(0, Math.round(parsed * 100)) : 0;
}

type TierRow = { min_weight_grams: number; max_weight_grams: number | ''; amount: string };
const emptyTier: TierRow = { min_weight_grams: 0, max_weight_grams: '', amount: '' };

const KINDS = [
    { value: 'flat', label: 'Flat rate' },
    { value: 'free', label: 'Free shipping' },
    { value: 'weight', label: 'Weight-based tiers' },
    { value: 'per_item', label: 'Per item' },
    { value: 'pickup', label: 'Store pickup' },
];

export default function ShippingMethodForm({
    method,
    zones,
    tiers = [],
}: {
    method?: ShippingMethod;
    zones: ShippingZone[];
    tiers?: ShippingRateTier[];
}) {
    const isEdit = Boolean(method);
    const form = useForm({
        code: method?.code ?? '',
        title: method?.title ?? '',
        description: method?.description ?? '',
        kind: method?.kind ?? 'flat',
        shipping_zone_id: (method?.shipping_zone_id ?? '') as number | '',
        amount_cents: method?.amount_cents ?? 0,
        per_item_cents: method?.per_item_cents ?? 0,
        min_order_cents: (method?.min_order_cents ?? null) as number | null,
        max_order_cents: (method?.max_order_cents ?? null) as number | null,
        is_active: method?.is_active ?? true,
        position: method?.position ?? 0,
        tiers: [] as { min_weight_grams: number; max_weight_grams: number | null; amount_cents: number }[],
    });
    const [amountInput, setAmountInput] = useState(centsToInput(method?.amount_cents ?? 0));
    const [perItemInput, setPerItemInput] = useState(centsToInput(method?.per_item_cents ?? 0));
    const [minOrderInput, setMinOrderInput] = useState(centsToInput(method?.min_order_cents));
    const [maxOrderInput, setMaxOrderInput] = useState(centsToInput(method?.max_order_cents));
    const [tierRows, setTierRows] = useState<TierRow[]>(
        tiers.length
            ? tiers.map((t) => ({
                  min_weight_grams: t.min_weight_grams,
                  max_weight_grams: t.max_weight_grams ?? '',
                  amount: centsToInput(t.amount_cents),
              }))
            : [emptyTier],
    );

    function setTier(index: number, patch: Partial<TierRow>) {
        setTierRows(tierRows.map((t, i) => (i === index ? { ...t, ...patch } : t)));
    }
    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            shipping_zone_id: data.shipping_zone_id === '' ? null : data.shipping_zone_id,
            tiers:
                data.kind === 'weight'
                    ? tierRows.map((t) => ({
                          min_weight_grams: t.min_weight_grams,
                          max_weight_grams: t.max_weight_grams === '' ? null : t.max_weight_grams,
                          amount_cents: parseCents(t.amount),
                      }))
                    : [],
        }));
        if (isEdit && method) form.post(`/admin/shipping/${method.id}`);
        else form.post('/admin/shipping');
    }
    const kind = form.data.kind;
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Shipping method"
                description="Customers pick from the methods available for their address at checkout. Rates are always computed on the server."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Title" required error={form.errors.title}>
                        <input
                            value={form.data.title}
                            onChange={(e) => form.setData('title', e.target.value)}
                            className={inputClass}
                            placeholder="Standard shipping"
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
                            placeholder="Delivered in 3–5 business days"
                        />
                    </FormField>
                    <FormField label="Kind" required error={form.errors.kind}>
                        <select
                            value={kind}
                            onChange={(e) => form.setData('kind', e.target.value as ShippingMethod['kind'])}
                            className={selectClass}
                        >
                            {KINDS.map((k) => (
                                <option key={k.value} value={k.value}>
                                    {k.label}
                                </option>
                            ))}
                        </select>
                    </FormField>
                    <FormField
                        label="Zone"
                        error={form.errors.shipping_zone_id}
                        hint="Everywhere, or only destinations in one zone."
                    >
                        <select
                            value={form.data.shipping_zone_id}
                            onChange={(e) =>
                                form.setData('shipping_zone_id', e.target.value === '' ? '' : Number(e.target.value))
                            }
                            className={selectClass}
                        >
                            <option value="">Everywhere</option>
                            {zones.map((zone) => (
                                <option key={zone.id} value={zone.id}>
                                    {zone.name}
                                </option>
                            ))}
                        </select>
                    </FormField>
                    {(kind === 'flat' || kind === 'pickup' || kind === 'per_item') && (
                        <FormField
                            label={kind === 'per_item' ? 'Base amount' : 'Amount'}
                            error={form.errors.amount_cents}
                        >
                            <input
                                inputMode="decimal"
                                value={amountInput}
                                onChange={(e) => {
                                    setAmountInput(e.target.value);
                                    form.setData('amount_cents', parseCents(e.target.value));
                                }}
                                className={inputClass}
                                placeholder="9.99"
                            />
                        </FormField>
                    )}
                    {kind === 'per_item' && (
                        <FormField label="Per item amount" error={form.errors.per_item_cents}>
                            <input
                                inputMode="decimal"
                                value={perItemInput}
                                onChange={(e) => {
                                    setPerItemInput(e.target.value);
                                    form.setData('per_item_cents', parseCents(e.target.value));
                                }}
                                className={inputClass}
                                placeholder="1.50"
                            />
                        </FormField>
                    )}
                    <FormField
                        label="Minimum order subtotal"
                        error={form.errors.min_order_cents}
                        hint="Blank = no minimum. Free shipping usually sets this."
                    >
                        <input
                            inputMode="decimal"
                            value={minOrderInput}
                            onChange={(e) => {
                                setMinOrderInput(e.target.value);
                                form.setData(
                                    'min_order_cents',
                                    e.target.value === '' ? null : parseCents(e.target.value),
                                );
                            }}
                            className={inputClass}
                            placeholder="75.00"
                        />
                    </FormField>
                    <FormField
                        label="Maximum order subtotal"
                        error={form.errors.max_order_cents}
                        hint="Blank = no maximum."
                    >
                        <input
                            inputMode="decimal"
                            value={maxOrderInput}
                            onChange={(e) => {
                                setMaxOrderInput(e.target.value);
                                form.setData(
                                    'max_order_cents',
                                    e.target.value === '' ? null : parseCents(e.target.value),
                                );
                            }}
                            className={inputClass}
                            placeholder=""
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
                    <label className="flex items-end gap-2 pb-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_active}
                            onChange={(e) => form.setData('is_active', e.target.checked)}
                        />
                        Active
                    </label>
                </div>
            </FormSection>
            {kind === 'weight' && (
                <FormSection
                    title="Weight tiers"
                    description="Cart weight uses each product's weight in grams. The first tier covering the total weight applies; leave max blank for no upper limit."
                >
                    <div className="space-y-4">
                        {tierRows.map((tier, index) => (
                            <div key={index} className="grid gap-3 sm:grid-cols-[1fr_1fr_140px_auto]">
                                <input
                                    type="number"
                                    min={0}
                                    value={tier.min_weight_grams}
                                    onChange={(e) => setTier(index, { min_weight_grams: Number(e.target.value) })}
                                    className={inputClass}
                                    placeholder="Min grams"
                                    aria-label="Min weight grams"
                                />
                                <input
                                    type="number"
                                    min={0}
                                    value={tier.max_weight_grams}
                                    onChange={(e) =>
                                        setTier(index, {
                                            max_weight_grams: e.target.value === '' ? '' : Number(e.target.value),
                                        })
                                    }
                                    className={inputClass}
                                    placeholder="Max grams"
                                    aria-label="Max weight grams"
                                />
                                <input
                                    inputMode="decimal"
                                    value={tier.amount}
                                    onChange={(e) => setTier(index, { amount: e.target.value })}
                                    className={inputClass}
                                    placeholder="Amount"
                                    aria-label="Tier amount"
                                />
                                <button
                                    type="button"
                                    className={secondaryButtonClass}
                                    onClick={() => setTierRows(tierRows.filter((_, i) => i !== index))}
                                >
                                    Remove
                                </button>
                            </div>
                        ))}
                        <button
                            type="button"
                            className={secondaryButtonClass}
                            onClick={() => setTierRows([...tierRows, emptyTier])}
                        >
                            Add tier
                        </button>
                        {form.errors.tiers && <p className="text-sm text-danger">{form.errors.tiers}</p>}
                    </div>
                </FormSection>
            )}
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save method' : 'Create method'}
                </button>
                <Link href="/admin/shipping" className={secondaryButtonClass}>
                    Cancel
                </Link>
            </div>
        </form>
    );
}
