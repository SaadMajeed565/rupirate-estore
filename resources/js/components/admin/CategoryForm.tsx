import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { Category, Channel, StoreLocale, Translation } from '../../types';
import PlatformFields from './PlatformFields';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

function slugify(value: string): string {
    return value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

type Props = {
    category?: Category;
    categories?: Category[];
    productCount?: number;
    channels?: Channel[];
    locales?: StoreLocale[];
    channelIds?: number[];
    translations?: Translation[];
};

export default function CategoryForm({
    category,
    categories = [],
    productCount,
    channels = [],
    locales = [],
    channelIds: initialChannelIds = [],
    translations: initialTranslations = [],
}: Props) {
    const isEdit = Boolean(category);
    const form = useForm({
        parent_id: (category?.parent_id ?? '') as number | '',
        name: category?.name ?? '',
        slug: category?.slug ?? '',
        description: category?.description ?? '',
        image_url: category?.image_url ?? '',
        position: category?.position ?? 0,
        is_active: category?.is_active ?? true,
    });
    const [slugTouched, setSlugTouched] = useState(isEdit);
    const [channelIds, setChannelIds] = useState<number[]>(initialChannelIds);
    const [translations, setTranslations] = useState<Translation[]>(initialTranslations);

    function onNameChange(value: string) {
        form.setData((data) => ({
            ...data,
            name: value,
            slug: slugTouched ? data.slug : slugify(value),
        }));
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.transform((data) => ({ ...data, channel_ids: channelIds, translations }));
        if (isEdit && category) {
            form.post(`/admin/categories/${category.slug}`);
        } else {
            form.post('/admin/categories');
        }
    }

    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection title="Category details" description="Collections help customers browse related products.">
                <div className="grid gap-5">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Name" required error={form.errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => onNameChange(e.target.value)}
                                className={inputClass}
                                placeholder="Home & living"
                            />
                        </FormField>
                        <FormField label="Slug" required error={form.errors.slug} hint="Used in the category URL.">
                            <input
                                value={form.data.slug}
                                onChange={(e) => {
                                    setSlugTouched(true);
                                    form.setData('slug', e.target.value);
                                }}
                                className={inputClass}
                                placeholder="home-living"
                            />
                        </FormField>
                    </div>
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField
                            label="Parent category"
                            error={form.errors.parent_id}
                            hint="Optional. Use for nested categories."
                        >
                            <select
                                value={form.data.parent_id}
                                onChange={(e) =>
                                    form.setData('parent_id', e.target.value ? Number(e.target.value) : '')
                                }
                                className={`${inputClass} bg-surface`}
                            >
                                <option value="">No parent (top level)</option>
                                {categories
                                    .filter((c) => c.id !== category?.id)
                                    .map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.name}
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
                    <FormField label="Description" error={form.errors.description}>
                        <textarea
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                            className={`${inputClass} min-h-28 resize-y`}
                            placeholder="A short introduction to this collection..."
                        />
                    </FormField>
                    <FormField
                        label="Image URL"
                        error={form.errors.image_url}
                        hint="Optional cover image for the collection."
                    >
                        <input
                            value={form.data.image_url}
                            onChange={(e) => form.setData('image_url', e.target.value)}
                            className={inputClass}
                            placeholder="https://..."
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
                                Show this category in storefront navigation.
                            </span>
                        </span>
                    </label>
                    {isEdit && productCount != null && (
                        <p className="rounded-[2px] bg-paper px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                            This category contains{' '}
                            <span className="font-medium text-[var(--color-ink)]">{productCount}</span>{' '}
                            {productCount === 1 ? 'product' : 'products'}. Move or delete them before removing the
                            category.
                        </p>
                    )}
                </div>
            </FormSection>

            <PlatformFields
                channels={channels}
                locales={locales}
                channelIds={channelIds}
                translations={translations}
                onChannelIds={setChannelIds}
                onTranslations={setTranslations}
            />

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                <Link href="/admin/categories" className={secondaryButtonClass}>
                    Cancel
                </Link>
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create category'}
                </button>
            </div>
        </form>
    );
}
