import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { Brand, Category, Product, ProductAttribute, ProductImage } from '../../types';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

function slugify(value: string): string {
    return value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

function centsToInput(cents?: number | null): string {
    return cents == null ? '' : (cents / 100).toFixed(2);
}

function parseCents(value: string): number {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? Math.max(0, Math.round(parsed * 100)) : 0;
}

type Props = {
    categories: Category[];
    brands?: Brand[];
    product?: Product;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
};

export default function ProductForm({ categories, brands = [], product, images = [], attributes = [] }: Props) {
    const isEdit = Boolean(product);
    const form = useForm({
        category_id: product?.category_id ?? categories[0]?.id ?? 0,
        brand_id: (product?.brand_id ?? '') as number | '',
        name: product?.name ?? '',
        slug: product?.slug ?? '',
        description: product?.description ?? '',
        price_cents: product?.price_cents ?? 0,
        compare_at_price_cents: (product?.compare_at_price_cents ?? null) as number | null,
        stock: product?.stock ?? 0,
        sku: product?.sku ?? '',
        image_url: product?.image_url ?? '',
        gallery_urls: (images.length ? images.map((i) => i.url) : ['']) as string[],
        attributes: (attributes.length ? attributes.map((a) => ({ name: a.name, value: a.value })) : [{ name: '', value: '' }]) as {name:string; value:string}[],
        is_featured: product?.is_featured ?? false,
        is_active: product?.is_active ?? true,
    });
    const [priceInput, setPriceInput] = useState(centsToInput(product?.price_cents ?? 0));
    const [compareInput, setCompareInput] = useState(centsToInput(product?.compare_at_price_cents));
    const [slugTouched, setSlugTouched] = useState(isEdit);

    function onNameChange(value: string) {
        form.setData((data) => ({
            ...data,
            name: value,
            slug: slugTouched ? data.slug : slugify(value),
        }));
    }

    function onPriceChange(value: string) {
        setPriceInput(value);
        form.setData('price_cents', parseCents(value));
    }

    function onCompareChange(value: string) {
        setCompareInput(value);
        form.setData('compare_at_price_cents', value.trim() === '' ? null : parseCents(value));
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && product) {
            form.post(`/admin/products/${product.slug}`);
        } else {
            form.post('/admin/products');
        }
    }

    const discountPercent =
        form.data.compare_at_price_cents && form.data.compare_at_price_cents > form.data.price_cents
            ? Math.round(
                  ((form.data.compare_at_price_cents - form.data.price_cents) / form.data.compare_at_price_cents) * 100,
              )
            : null;

    return (
        <form onSubmit={submit} className="space-y-6">
            <div className="grid gap-6 xl:grid-cols-[1.35fr_0.85fr]">
                <div className="space-y-6">
                    <FormSection
                        title="Product details"
                        description="The name and story customers see on the storefront."
                    >
                        <div className="grid gap-5">
                            <div className="grid gap-5 sm:grid-cols-2">
                                <FormField label="Product name" required error={form.errors.name}>
                                    <input
                                        value={form.data.name}
                                        onChange={(e) => onNameChange(e.target.value)}
                                        className={inputClass}
                                        placeholder="Linen throw blanket"
                                    />
                                </FormField>
                                <FormField
                                    label="Slug"
                                    required
                                    error={form.errors.slug}
                                    hint="Used in the product URL."
                                >
                                    <input
                                        value={form.data.slug}
                                        onChange={(e) => {
                                            setSlugTouched(true);
                                            form.setData('slug', e.target.value);
                                        }}
                                        className={inputClass}
                                        placeholder="linen-throw-blanket"
                                    />
                                </FormField>
                            </div>
                            <FormField label="Description" error={form.errors.description}>
                                <textarea
                                    value={form.data.description}
                                    onChange={(e) => form.setData('description', e.target.value)}
                                    className={`${inputClass} min-h-36 resize-y`}
                                    placeholder="Describe materials, dimensions, care instructions..."
                                />
                            </FormField>
                        </div>
                    </FormSection>

                    <FormSection title="Pricing & inventory" description="Prices are entered in your store currency.">
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Price" required error={form.errors.price_cents}>
                                <input
                                    inputMode="decimal"
                                    value={priceInput}
                                    onChange={(e) => onPriceChange(e.target.value)}
                                    className={inputClass}
                                    placeholder="0.00"
                                />
                            </FormField>
                            <FormField
                                label="Compare-at price"
                                error={form.errors.compare_at_price_cents}
                                hint={
                                    discountPercent
                                        ? `Displays a ${discountPercent}% sale badge.`
                                        : 'Optional original price shown struck through.'
                                }
                            >
                                <input
                                    inputMode="decimal"
                                    value={compareInput}
                                    onChange={(e) => onCompareChange(e.target.value)}
                                    className={inputClass}
                                    placeholder="0.00"
                                />
                            </FormField>
                            <FormField label="Stock quantity" required error={form.errors.stock}>
                                <input
                                    type="number"
                                    min={0}
                                    value={form.data.stock}
                                    onChange={(e) => form.setData('stock', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </FormField>
                            <FormField label="SKU" error={form.errors.sku} hint="Optional internal stock keeping unit.">
                                <input
                                    value={form.data.sku}
                                    onChange={(e) => form.setData('sku', e.target.value)}
                                    className={inputClass}
                                    placeholder="SKU-001"
                                />
                            </FormField>
                        </div>
                    </FormSection>
                </div>

                <div className="space-y-6">
                    <FormSection title="Organization" description="Group the product and add a cover image.">
                        <div className="grid gap-5">
                            <FormField label="Category" required error={form.errors.category_id}>
                                <select value={form.data.category_id} onChange={(e) => form.setData('category_id', Number(e.target.value))} className={`${inputClass} bg-white`}>
                                    {categories.length === 0 && <option value={0}>No categories yet</option>}
                                    {categories.map((category) => (<option key={category.id} value={category.id}>{category.name}</option>))}
                                </select>
                            </FormField>
                            <FormField label="Brand" error={form.errors.brand_id}>
                                <select value={form.data.brand_id} onChange={(e) => form.setData('brand_id', e.target.value ? Number(e.target.value) : '')} className={`${inputClass} bg-white`}>
                                    <option value="">No brand</option>
                                    {brands.map((brand) => (<option key={brand.id} value={brand.id}>{brand.name}</option>))}
                                </select>
                            </FormField>
                            <FormField
                                label="Image URL"
                                error={form.errors.image_url}
                                hint="Paste a hosted image link."
                            >
                                <input
                                    value={form.data.image_url}
                                    onChange={(e) => form.setData('image_url', e.target.value)}
                                    className={inputClass}
                                    placeholder="https://..."
                                />
                            </FormField>
                            <div className="flex items-center gap-4 rounded-[2px] border border-dashed border-[var(--color-line)] bg-[var(--color-paper)] p-3">
                                <div className="h-20 w-20 shrink-0 overflow-hidden rounded-[2px] bg-[#ece7df]">
                                    {form.data.image_url ? (
                                        <img
                                            src={form.data.image_url}
                                            alt="Preview"
                                            className="h-full w-full object-cover"
                                        />
                                    ) : (
                                        <span className="flex h-full w-full items-center justify-center text-[10px] tracking-[0.14em] text-[var(--color-muted)] uppercase">
                                            Preview
                                        </span>
                                    )}
                                </div>
                                <p className="text-xs leading-5 text-[var(--color-muted)]">
                                    Square images look best. The preview updates as you type.
                                </p>
                            </div>
                            <FormField label="Gallery image URLs" hint="One per line/entry. These show on the product page.">
                                <div className="space-y-2">
                                    {form.data.gallery_urls.map((url, idx) => (
                                        <div key={idx} className="flex gap-2">
                                            <input value={url} onChange={(e) => { const next=[...form.data.gallery_urls]; next[idx]=e.target.value; form.setData('gallery_urls', next); }} className={inputClass} placeholder="https://..." />
                                            <button type="button" className={secondaryButtonClass} onClick={() => form.setData('gallery_urls', form.data.gallery_urls.filter((_,i)=>i!==idx))}>Remove</button>
                                        </div>
                                    ))}
                                    <button type="button" className={secondaryButtonClass} onClick={() => form.setData('gallery_urls', [...form.data.gallery_urls, ''])}>Add image</button>
                                </div>
                            </FormField>
                            <FormField label="Attributes" hint="Simple product specs (e.g. Material = Linen).">
                                <div className="space-y-2">
                                    {form.data.attributes.map((attr, idx) => (
                                        <div key={idx} className="grid grid-cols-[1fr_1fr_auto] gap-2">
                                            <input value={attr.name} onChange={(e) => { const next=[...form.data.attributes]; next[idx]={...next[idx], name:e.target.value}; form.setData('attributes', next); }} className={inputClass} placeholder="Name" />
                                            <input value={attr.value} onChange={(e) => { const next=[...form.data.attributes]; next[idx]={...next[idx], value:e.target.value}; form.setData('attributes', next); }} className={inputClass} placeholder="Value" />
                                            <button type="button" className={secondaryButtonClass} onClick={() => form.setData('attributes', form.data.attributes.filter((_,i)=>i!==idx))}>Remove</button>
                                        </div>
                                    ))}
                                    <button type="button" className={secondaryButtonClass} onClick={() => form.setData('attributes', [...form.data.attributes, {name:'', value:''}])}>Add attribute</button>
                                </div>
                            </FormField>
                        </div>
                    </FormSection>

                    <FormSection title="Visibility" description="Control where this product appears.">
                        <div className="grid gap-3">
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
                                        Visible and purchasable in the storefront.
                                    </span>
                                </span>
                            </label>
                            <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm">
                                <input
                                    type="checkbox"
                                    className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                    checked={form.data.is_featured}
                                    onChange={(e) => form.setData('is_featured', e.target.checked)}
                                />
                                <span>
                                    <span className="block font-medium">Featured</span>
                                    <span className="mt-0.5 block text-xs text-[var(--color-muted)]">
                                        Highlight on the homepage and curated sections.
                                    </span>
                                </span>
                            </label>
                        </div>
                    </FormSection>
                </div>
            </div>

            <div
                className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
            >
                <Link href="/admin/products" className={secondaryButtonClass}>
                    Cancel
                </Link>
                <div className="flex flex-wrap items-center justify-end gap-3">
                    {form.hasErrors && <p className="text-xs text-[#b45443]">Please fix the highlighted fields.</p>}
                    <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                        {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create product'}
                    </button>
                </div>
            </div>
        </form>
    );
}
