import { Link, useForm } from '@inertiajs/react';
import type { AttributeFamily, CatalogAttribute } from '../../types';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

type Props = {
    family?: AttributeFamily;
    attributes?: CatalogAttribute[];
    assignedAttributeIds?: number[];
    onCancel?: () => void;
};

export default function FamilyForm({ family, attributes = [], assignedAttributeIds = [], onCancel }: Props) {
    const isEdit = Boolean(family);
    const form = useForm({
        name: family?.name ?? '',
        code: family?.code ?? '',
        position: family?.position ?? 0,
        attribute_ids: assignedAttributeIds as number[],
    });

    function toggle(id: number, checked: boolean) {
        form.setData(
            'attribute_ids',
            checked ? [...form.data.attribute_ids, id] : form.data.attribute_ids.filter((value) => value !== id),
        );
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && family) {
            form.post(`/admin/families/${family.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        } else {
            form.post('/admin/families', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        }
    }

    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection title="Family details" description="Group the attributes a kind of product uses.">
                <div className="grid gap-5">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Name" required error={form.errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                className={inputClass}
                                placeholder="Clothing"
                            />
                        </FormField>
                        <FormField
                            label="Code"
                            required
                            error={form.errors.code}
                            hint="Stable identifier, e.g. clothing."
                        >
                            <input
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value)}
                                className={inputClass}
                                placeholder="clothing"
                            />
                        </FormField>
                    </div>
                    <FormField label="Position" error={form.errors.position} hint="Lower numbers appear first.">
                        <input
                            type="number"
                            value={form.data.position}
                            onChange={(e) => form.setData('position', Number(e.target.value))}
                            className={inputClass}
                        />
                    </FormField>
                </div>
            </FormSection>

            <FormSection title="Attributes" description="Choose which attributes belong to this family.">
                {attributes.length === 0 ? (
                    <p className="text-sm text-[var(--color-muted)]">
                        No attributes yet.{' '}
                        <Link href="/admin/attributes/create" className="text-[var(--color-moss)] hover:underline">
                            Create an attribute
                        </Link>{' '}
                        first.
                    </p>
                ) : (
                    <div className="grid gap-3 sm:grid-cols-2">
                        {attributes.map((attribute) => (
                            <label
                                key={attribute.id}
                                className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                            >
                                <input
                                    type="checkbox"
                                    className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                    checked={form.data.attribute_ids.includes(attribute.id)}
                                    onChange={(e) => toggle(attribute.id, e.target.checked)}
                                />
                                <span>
                                    <span className="block font-medium">{attribute.name}</span>
                                    <span className="mt-0.5 block text-xs text-[var(--color-muted)]">
                                        {attribute.code} · {attribute.kind}
                                        {attribute.is_configurable ? ' · configurable' : ''}
                                    </span>
                                </span>
                            </label>
                        ))}
                    </div>
                )}
                {form.errors.attribute_ids && <p className="mt-3 text-xs text-danger">{form.errors.attribute_ids}</p>}
            </FormSection>

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/catalog-structure?tab=families" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create family'}
                </button>
            </div>
        </form>
    );
}
