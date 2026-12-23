import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { Brand } from '../../types';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

function slugify(value: string): string {
    return value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

type Props = { brand?: Brand; productCount?: number; onCancel?: () => void };

export default function BrandForm({ brand, productCount, onCancel }: Props) {
    const isEdit = Boolean(brand);
    const form = useForm({
        name: brand?.name ?? '',
        slug: brand?.slug ?? '',
        description: brand?.description ?? '',
        is_active: brand?.is_active ?? true,
    });
    const [slugTouched, setSlugTouched] = useState(isEdit);

    function onNameChange(value: string) {
        form.setData((data) => ({
            ...data,
            name: value,
            slug: slugTouched ? data.slug : slugify(value),
        }));
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && brand) {
            form.post(`/admin/brands/${brand.slug}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        } else {
            form.post('/admin/brands', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        }
    }

    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection title="Brand details" description="Brands help customers shop by maker.">
                <div className="grid gap-5">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Name" required error={form.errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => onNameChange(e.target.value)}
                                className={inputClass}
                                placeholder="Northwind"
                            />
                        </FormField>
                        <FormField label="Slug" required error={form.errors.slug} hint="Used in brand URLs.">
                            <input
                                value={form.data.slug}
                                onChange={(e) => {
                                    setSlugTouched(true);
                                    form.setData('slug', e.target.value);
                                }}
                                className={inputClass}
                                placeholder="northwind"
                            />
                        </FormField>
                    </div>
                    <FormField label="Description" error={form.errors.description}>
                        <textarea
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                            className={`${inputClass} min-h-28 resize-y`}
                            placeholder="A short introduction to this brand..."
                        />
                    </FormField>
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
                                Show this brand in the storefront.
                            </span>
                        </span>
                    </label>
                    {isEdit && productCount != null && (
                        <p className="rounded-[2px] bg-paper px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                            This brand has <span className="font-medium text-[var(--color-ink)]">{productCount}</span>{' '}
                            {productCount === 1 ? 'product' : 'products'}. Deleting the brand keeps those products and
                            clears their brand.
                        </p>
                    )}
                </div>
            </FormSection>

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/brands" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create brand'}
                </button>
            </div>
        </form>
    );
}
