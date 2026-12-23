import { Link, useForm } from '@inertiajs/react';
import type { AttributeOption, CatalogAttribute } from '../../types';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

const kinds = ['text', 'textarea', 'select', 'multiselect', 'boolean', 'price', 'date', 'image', 'file'];

type Props = { attribute?: CatalogAttribute; options?: AttributeOption[] };

export default function AttributeForm({ attribute, options = [] }: Props) {
    const isEdit = Boolean(attribute);
    const form = useForm({
        code: attribute?.code ?? '',
        name: attribute?.name ?? '',
        kind: attribute?.kind ?? 'text',
        is_configurable: attribute?.is_configurable ?? false,
        is_filterable: attribute?.is_filterable ?? false,
        is_required: attribute?.is_required ?? false,
        position: attribute?.position ?? 0,
        options: (options.length
            ? options.map((o) => ({ label: o.label, value: o.value, swatch: o.swatch ?? '' }))
            : [{ label: '', value: '', swatch: '' }]) as { label: string; value: string; swatch: string }[],
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && attribute) {
            form.post(`/admin/attributes/${attribute.id}`);
        } else {
            form.post('/admin/attributes');
        }
    }

    const flags: { key: 'is_configurable' | 'is_filterable' | 'is_required'; label: string; hint: string }[] = [
        { key: 'is_configurable', label: 'Configurable', hint: 'Can drive product variants (e.g. color, size).' },
        { key: 'is_filterable', label: 'Filterable', hint: 'Shoppers can filter listings by this attribute.' },
        { key: 'is_required', label: 'Required', hint: 'Products in a family using it should provide a value.' },
    ];

    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection title="Attribute details" description="Define a reusable product attribute.">
                <div className="grid gap-5">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Name" required error={form.errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                className={inputClass}
                                placeholder="Color"
                            />
                        </FormField>
                        <FormField label="Code" required error={form.errors.code} hint="Stable identifier, e.g. color.">
                            <input
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value)}
                                className={inputClass}
                                placeholder="color"
                            />
                        </FormField>
                    </div>
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Type" required error={form.errors.kind}>
                            <select
                                value={form.data.kind}
                                onChange={(e) => form.setData('kind', e.target.value)}
                                className={`${inputClass} bg-surface`}
                            >
                                {kinds.map((kind) => (
                                    <option key={kind} value={kind}>
                                        {kind}
                                    </option>
                                ))}
                            </select>
                        </FormField>
                        <FormField label="Position" error={form.errors.position} hint="Lower numbers appear first.">
                            <input
                                type="number"
                                value={form.data.position}
                                onChange={(e) => form.setData('position', Number(e.target.value))}
                                className={inputClass}
                            />
                        </FormField>
                    </div>
                    <div className="grid gap-3 sm:grid-cols-3">
                        {flags.map((flag) => (
                            <label
                                key={flag.key}
                                className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                            >
                                <input
                                    type="checkbox"
                                    className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                    checked={form.data[flag.key]}
                                    onChange={(e) => form.setData(flag.key, e.target.checked)}
                                />
                                <span>
                                    <span className="block font-medium">{flag.label}</span>
                                    <span className="mt-0.5 block text-xs text-[var(--color-muted)]">{flag.hint}</span>
                                </span>
                            </label>
                        ))}
                    </div>
                </div>
            </FormSection>

            <FormSection
                title="Options"
                description="Choices for select and multiselect attributes. Leave blank for free-form types."
            >
                <div className="space-y-2">
                    {form.data.options.map((option, idx) => (
                        <div key={idx} className="grid grid-cols-[1fr_1fr_1fr_auto] gap-2">
                            <input
                                value={option.label}
                                onChange={(e) => {
                                    const next = [...form.data.options];
                                    next[idx] = { ...next[idx], label: e.target.value };
                                    form.setData('options', next);
                                }}
                                className={inputClass}
                                placeholder="Label (Red)"
                            />
                            <input
                                value={option.value}
                                onChange={(e) => {
                                    const next = [...form.data.options];
                                    next[idx] = { ...next[idx], value: e.target.value };
                                    form.setData('options', next);
                                }}
                                className={inputClass}
                                placeholder="Value (red)"
                            />
                            <input
                                value={option.swatch}
                                onChange={(e) => {
                                    const next = [...form.data.options];
                                    next[idx] = { ...next[idx], swatch: e.target.value };
                                    form.setData('options', next);
                                }}
                                className={inputClass}
                                placeholder="Swatch (#c0392b)"
                            />
                            <button
                                type="button"
                                className={secondaryButtonClass}
                                onClick={() =>
                                    form.setData(
                                        'options',
                                        form.data.options.filter((_, i) => i !== idx),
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
                        onClick={() =>
                            form.setData('options', [...form.data.options, { label: '', value: '', swatch: '' }])
                        }
                    >
                        Add option
                    </button>
                </div>
            </FormSection>

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                <Link href="/admin/catalog-structure?tab=attributes" className={secondaryButtonClass}>
                    Cancel
                </Link>
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create attribute'}
                </button>
            </div>
        </form>
    );
}
