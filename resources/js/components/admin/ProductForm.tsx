import { Link, router, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type {
    AttributeFamily,
    Brand,
    Category,
    Channel,
    ConfigurableAttribute,
    Product,
    ProductAttribute,
    ProductComponent,
    ProductDownload,
    ProductImage,
    ProductOption,
    ProductRelation,
    ProductVariant,
    StoreLocale,
    TaxCategory,
    Translation,
} from '../../types';
import PlatformFields from './PlatformFields';
import { ProductImage as ProductImageView } from '../ProductImage';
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

const productTypes = [
    { value: 'simple', label: 'Simple' },
    { value: 'configurable', label: 'Configurable (variants)' },
    { value: 'virtual', label: 'Virtual' },
    { value: 'downloadable', label: 'Downloadable' },
    { value: 'grouped', label: 'Grouped' },
    { value: 'bundle', label: 'Bundle' },
    { value: 'booking', label: 'Booking' },
];

type VariantRow = {
    id: number | null;
    sku: string;
    name: string;
    price: string;
    compare_at_price: string;
    stock: number;
    image_url: string;
    options: string;
    is_active: boolean;
};

type RelationRow = { related_product_id: number; kind: string };
type ComponentRow = { component_product_id: number; quantity: number; is_required: boolean };
type DownloadRow = { name: string; url: string; downloads_limit: number | '' };

type Props = {
    categories: Category[];
    brands?: Brand[];
    families?: AttributeFamily[];
    product?: Product;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
    variants?: ProductVariant[];
    relations?: ProductRelation[];
    components?: ProductComponent[];
    downloads?: ProductDownload[];
    allProducts?: ProductOption[];
    configurableAttributes?: ConfigurableAttribute[];
    channels?: Channel[];
    locales?: StoreLocale[];
    taxCategories?: TaxCategory[];
    channelIds?: number[];
    translations?: Translation[];
};

export default function ProductForm({
    categories,
    brands = [],
    families = [],
    product,
    images = [],
    attributes = [],
    variants = [],
    relations = [],
    components = [],
    downloads = [],
    allProducts = [],
    configurableAttributes = [],
    channels = [],
    locales = [],
    taxCategories = [],
    channelIds: initialChannelIds = [],
    translations: initialTranslations = [],
}: Props) {
    const isEdit = Boolean(product);
    const form = useForm({
        category_id: product?.category_id ?? categories[0]?.id ?? 0,
        brand_id: (product?.brand_id ?? '') as number | '',
        product_type: product?.product_type ?? 'simple',
        attribute_family_id: (product?.attribute_family_id ?? '') as number | '',
        tax_category_id: (product?.tax_category_id ?? '') as number | '',
        name: product?.name ?? '',
        slug: product?.slug ?? '',
        description: product?.description ?? '',
        price_cents: product?.price_cents ?? 0,
        compare_at_price_cents: (product?.compare_at_price_cents ?? null) as number | null,
        stock: product?.stock ?? 0,
        sku: product?.sku ?? '',
        image_url: product?.image_url ?? '',
        meta_title: product?.meta_title ?? '',
        meta_description: product?.meta_description ?? '',
        meta_keywords: product?.meta_keywords ?? '',
        weight_grams: (product?.weight_grams ?? '') as number | '',
        low_stock_threshold: product?.low_stock_threshold ?? 5,
        backorder_policy: product?.backorder_policy ?? 'deny',
        gallery_urls: (images.length ? images.map((i) => i.url) : ['']) as string[],
        attributes: (attributes.length
            ? attributes.map((a) => ({ name: a.name, value: a.value }))
            : [{ name: '', value: '' }]) as { name: string; value: string }[],
        is_featured: product?.is_featured ?? false,
        is_active: product?.is_active ?? true,
    });
    const [priceInput, setPriceInput] = useState(centsToInput(product?.price_cents ?? 0));
    const [compareInput, setCompareInput] = useState(centsToInput(product?.compare_at_price_cents));
    const [slugTouched, setSlugTouched] = useState(isEdit);
    const [variantRows, setVariantRows] = useState<VariantRow[]>(
        variants.map((variant) => ({
            id: variant.id,
            sku: variant.sku ?? '',
            name: variant.name,
            price: centsToInput(variant.price_cents),
            compare_at_price: centsToInput(variant.compare_at_price_cents),
            stock: variant.stock,
            image_url: variant.image_url ?? '',
            options: variant.options ?? '',
            is_active: variant.is_active ?? true,
        })),
    );

    const [relationRows, setRelationRows] = useState<RelationRow[]>(
        relations.map((relation) => ({ related_product_id: relation.related_product_id, kind: relation.kind })),
    );
    const [componentRows, setComponentRows] = useState<ComponentRow[]>(
        components.map((component) => ({
            component_product_id: component.component_product_id,
            quantity: component.quantity,
            is_required: component.is_required ?? false,
        })),
    );
    const [downloadRows, setDownloadRows] = useState<DownloadRow[]>(
        downloads.map((download) => ({
            name: download.name,
            url: download.url,
            downloads_limit: download.downloads_limit ?? '',
        })),
    );
    const [builderAttributeIds, setBuilderAttributeIds] = useState<number[]>([]);
    const [channelIds, setChannelIds] = useState<number[]>(initialChannelIds);
    const [translations, setTranslations] = useState<Translation[]>(initialTranslations);

    function generateVariants() {
        if (!product || builderAttributeIds.length === 0) return;
        router.post(`/admin/products/${product.slug}/variants/generate`, { attribute_ids: builderAttributeIds });
    }

    function updateVariant(idx: number, patch: Partial<VariantRow>) {
        setVariantRows((rows) => rows.map((row, i) => (i === idx ? { ...row, ...patch } : row)));
    }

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
        form.transform((data) => ({
            ...data,
            brand_id: data.brand_id === '' ? null : data.brand_id,
            attribute_family_id: data.attribute_family_id === '' ? null : data.attribute_family_id,
            tax_category_id: data.tax_category_id === '' ? null : data.tax_category_id,
            channel_ids: channelIds,
            translations,
            weight_grams: data.weight_grams === '' ? null : data.weight_grams,
            meta_title: data.meta_title.trim() === '' ? null : data.meta_title,
            meta_description: data.meta_description.trim() === '' ? null : data.meta_description,
            meta_keywords: data.meta_keywords.trim() === '' ? null : data.meta_keywords,
            relations: relationRows.filter((row) => row.related_product_id > 0),
            components: componentRows.filter((row) => row.component_product_id > 0),
            downloads: downloadRows
                .filter((row) => row.name.trim() !== '' && row.url.trim() !== '')
                .map((row) => ({
                    name: row.name,
                    url: row.url,
                    downloads_limit: row.downloads_limit === '' ? null : row.downloads_limit,
                })),
            variants: variantRows.map((row) => ({
                id: row.id,
                sku: row.sku.trim() === '' ? null : row.sku,
                name: row.name,
                price_cents: parseCents(row.price),
                compare_at_price_cents: row.compare_at_price.trim() === '' ? null : parseCents(row.compare_at_price),
                stock: row.stock,
                image_url: row.image_url.trim() === '' ? null : row.image_url,
                options: row.options.trim() === '' ? null : row.options,
                is_active: row.is_active,
            })),
        }));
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

    const initialLocal = useRef(
        JSON.stringify({ variantRows, relationRows, componentRows, downloadRows, channelIds, translations }),
    );
    const localDirty =
        JSON.stringify({ variantRows, relationRows, componentRows, downloadRows, channelIds, translations }) !==
        initialLocal.current;
    const isDirty = form.isDirty || localDirty;

    const typeSection =
        form.data.product_type === 'configurable'
            ? { id: 'variants', label: 'Variants' }
            : form.data.product_type === 'grouped' || form.data.product_type === 'bundle'
              ? { id: 'components', label: 'Components' }
              : form.data.product_type === 'downloadable'
                ? { id: 'downloads', label: 'Downloads' }
                : form.data.product_type === 'booking'
                  ? { id: 'booking', label: 'Booking' }
                  : null;
    const sections = [
        { id: 'basics', label: 'Basics' },
        { id: 'pricing', label: 'Pricing' },
        { id: 'inventory', label: 'Inventory' },
        ...(typeSection ? [typeSection] : []),
        { id: 'organization', label: 'Organization' },
        { id: 'visibility', label: 'Visibility' },
        { id: 'relations', label: 'Relations' },
        { id: 'seo', label: 'SEO' },
        { id: 'channels', label: 'Channels' },
        ...(locales.some((locale) => !locale.is_default) ? [{ id: 'translations', label: 'Translations' }] : []),
    ];

    const fieldSection: Record<string, string> = {
        name: 'basics',
        slug: 'basics',
        description: 'basics',
        price_cents: 'pricing',
        compare_at_price_cents: 'pricing',
        tax_category_id: 'organization',
        stock: 'inventory',
        low_stock_threshold: 'inventory',
        backorder_policy: 'inventory',
        sku: 'inventory',
        weight_grams: 'inventory',
        category_id: 'organization',
        brand_id: 'organization',
        product_type: 'organization',
        attribute_family_id: 'organization',
        image_url: 'organization',
        gallery_urls: 'organization',
        attributes: 'organization',
        is_active: 'visibility',
        is_featured: 'visibility',
        variants: 'variants',
        components: 'components',
        downloads: 'downloads',
        relations: 'relations',
        meta_title: 'seo',
        meta_description: 'seo',
        meta_keywords: 'seo',
        channel_ids: 'channels',
        translations: 'translations',
    };
    const errorEntries = Object.entries(form.errors).filter(([, message]) => Boolean(message)) as [string, string][];
    const sectionFor = (field: string) => fieldSection[field] ?? fieldSection[field.split('.')[0]] ?? 'basics';
    const sectionsWithErrors = new Set(errorEntries.map(([field]) => sectionFor(field)));

    const [activeSection, setActiveSection] = useState('basics');
    useEffect(() => {
        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    if (entry.isIntersecting) setActiveSection(entry.target.id);
                }
            },
            { rootMargin: '-25% 0px -65% 0px' },
        );
        for (const section of sections) {
            const el = document.getElementById(section.id);
            if (el) observer.observe(el);
        }
        return () => observer.disconnect();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [form.data.product_type, locales.length]);

    function jumpTo(id: string) {
        document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
        setActiveSection(id);
    }

    return (
        <form onSubmit={submit} className="space-y-6">
            <nav
                aria-label="Product form sections"
                className="sticky top-0 z-20 -mx-1 overflow-x-auto bg-[var(--color-paper)]/95 px-1 py-2 backdrop-blur"
            >
                <div className="flex min-w-max gap-1.5">
                    {sections.map((section) => (
                        <button
                            key={section.id}
                            type="button"
                            onClick={() => jumpTo(section.id)}
                            aria-current={activeSection === section.id ? 'true' : undefined}
                            className={`inline-flex items-center gap-1.5 rounded-full border px-3.5 py-1.5 text-sm transition ${
                                activeSection === section.id
                                    ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white'
                                    : 'border-[var(--color-line)] bg-surface text-[var(--color-ink)] hover:bg-paper'
                            }`}
                        >
                            {sectionsWithErrors.has(section.id) && (
                                <span aria-label="has errors" className="h-2 w-2 rounded-full bg-danger" />
                            )}
                            {section.label}
                        </button>
                    ))}
                </div>
            </nav>
            <div className="grid gap-6 xl:grid-cols-[1.35fr_0.85fr]">
                <div className="space-y-6">
                    <FormSection
                        id="basics"
                        title="Basics"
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

                    <FormSection id="pricing" title="Pricing" description="Prices are entered in your store currency.">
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
                        </div>
                    </FormSection>

                    <FormSection
                        id="inventory"
                        title="Inventory"
                        description="Stock, thresholds, backorders and shipping weight."
                    >
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Stock quantity" required error={form.errors.stock}>
                                <input
                                    type="number"
                                    min={0}
                                    value={form.data.stock}
                                    onChange={(e) => form.setData('stock', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </FormField>
                            <FormField
                                label="Low-stock threshold"
                                error={form.errors.low_stock_threshold}
                                hint="Admins are notified at or below this available quantity."
                            >
                                <input
                                    type="number"
                                    min={0}
                                    value={form.data.low_stock_threshold}
                                    onChange={(e) => form.setData('low_stock_threshold', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </FormField>
                            <FormField
                                label="Backorders"
                                error={form.errors.backorder_policy}
                                hint="Allow orders past zero stock, optionally notifying the customer."
                            >
                                <select
                                    value={form.data.backorder_policy}
                                    onChange={(e) => form.setData('backorder_policy', e.target.value)}
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value="deny">Do not allow</option>
                                    <option value="allow">Allow</option>
                                    <option value="notify">Allow and notify customer</option>
                                </select>
                            </FormField>
                            <FormField label="SKU" error={form.errors.sku} hint="Optional internal stock keeping unit.">
                                <input
                                    value={form.data.sku}
                                    onChange={(e) => form.setData('sku', e.target.value)}
                                    className={inputClass}
                                    placeholder="SKU-001"
                                />
                            </FormField>
                            <FormField
                                label="Weight (grams)"
                                error={form.errors.weight_grams}
                                hint="Used for shipping rates."
                            >
                                <input
                                    type="number"
                                    min={0}
                                    value={form.data.weight_grams}
                                    onChange={(e) =>
                                        form.setData(
                                            'weight_grams',
                                            e.target.value === '' ? '' : Number(e.target.value),
                                        )
                                    }
                                    className={inputClass}
                                    placeholder="500"
                                />
                            </FormField>
                        </div>
                    </FormSection>

                    <FormSection
                        id="seo"
                        title="SEO & sharing"
                        description="Optional metadata for search engines and social previews."
                    >
                        <div className="grid gap-5">
                            <FormField label="Meta title" error={form.errors.meta_title}>
                                <input
                                    value={form.data.meta_title}
                                    onChange={(e) => form.setData('meta_title', e.target.value)}
                                    className={inputClass}
                                    placeholder="Defaults to the product name"
                                />
                            </FormField>
                            <FormField label="Meta description" error={form.errors.meta_description}>
                                <textarea
                                    value={form.data.meta_description}
                                    onChange={(e) => form.setData('meta_description', e.target.value)}
                                    className={`${inputClass} min-h-24 resize-y`}
                                    placeholder="A short summary for search results..."
                                />
                            </FormField>
                            <FormField label="Meta keywords" error={form.errors.meta_keywords}>
                                <input
                                    value={form.data.meta_keywords}
                                    onChange={(e) => form.setData('meta_keywords', e.target.value)}
                                    className={inputClass}
                                    placeholder="linen, blanket, home"
                                />
                            </FormField>
                        </div>
                    </FormSection>
                </div>

                <div className="space-y-6">
                    <FormSection
                        id="organization"
                        title="Organization & media"
                        description="Group the product and add a cover image."
                    >
                        <div className="grid gap-5">
                            <FormField label="Category" required error={form.errors.category_id}>
                                <select
                                    value={form.data.category_id}
                                    onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                    className={`${inputClass} bg-surface`}
                                >
                                    {categories.length === 0 && <option value={0}>No categories yet</option>}
                                    {categories.map((category) => (
                                        <option key={category.id} value={category.id}>
                                            {category.name}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Brand" error={form.errors.brand_id}>
                                <select
                                    value={form.data.brand_id}
                                    onChange={(e) =>
                                        form.setData('brand_id', e.target.value ? Number(e.target.value) : '')
                                    }
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value="">No brand</option>
                                    {brands.map((brand) => (
                                        <option key={brand.id} value={brand.id}>
                                            {brand.name}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Product type" required error={form.errors.product_type}>
                                <select
                                    value={form.data.product_type}
                                    onChange={(e) => form.setData('product_type', e.target.value)}
                                    className={`${inputClass} bg-surface`}
                                >
                                    {productTypes.map((type) => (
                                        <option key={type.value} value={type.value}>
                                            {type.label}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Attribute family" error={form.errors.attribute_family_id}>
                                <select
                                    value={form.data.attribute_family_id}
                                    onChange={(e) =>
                                        form.setData(
                                            'attribute_family_id',
                                            e.target.value ? Number(e.target.value) : '',
                                        )
                                    }
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value="">No family</option>
                                    {families.map((family) => (
                                        <option key={family.id} value={family.id}>
                                            {family.name}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Tax category" error={form.errors.tax_category_id}>
                                <select
                                    value={form.data.tax_category_id}
                                    onChange={(e) =>
                                        form.setData('tax_category_id', e.target.value ? Number(e.target.value) : '')
                                    }
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value="">No tax</option>
                                    {taxCategories.map((taxCategory) => (
                                        <option key={taxCategory.id} value={taxCategory.id}>
                                            {taxCategory.name}
                                        </option>
                                    ))}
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
                                <div className="h-20 w-20 shrink-0 overflow-hidden rounded-[2px] bg-sand">
                                    {form.data.image_url ? (
                                        <ProductImageView
                                            src={form.data.image_url}
                                            alt={form.data.name || 'Preview'}
                                            compact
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
                            <FormField
                                label="Gallery image URLs"
                                hint="One per line/entry. These show on the product page."
                            >
                                <div className="space-y-2">
                                    {form.data.gallery_urls.map((url, idx) => (
                                        <div key={idx} className="flex gap-2">
                                            <input
                                                value={url}
                                                onChange={(e) => {
                                                    const next = [...form.data.gallery_urls];
                                                    next[idx] = e.target.value;
                                                    form.setData('gallery_urls', next);
                                                }}
                                                className={inputClass}
                                                placeholder="https://..."
                                            />
                                            <button
                                                type="button"
                                                className={secondaryButtonClass}
                                                onClick={() =>
                                                    form.setData(
                                                        'gallery_urls',
                                                        form.data.gallery_urls.filter((_, i) => i !== idx),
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
                                        onClick={() => form.setData('gallery_urls', [...form.data.gallery_urls, ''])}
                                    >
                                        Add image
                                    </button>
                                </div>
                            </FormField>
                            <FormField label="Attributes" hint="Simple product specs (e.g. Material = Linen).">
                                <div className="space-y-2">
                                    {form.data.attributes.map((attr, idx) => (
                                        <div key={idx} className="grid grid-cols-[1fr_1fr_auto] gap-2">
                                            <input
                                                value={attr.name}
                                                onChange={(e) => {
                                                    const next = [...form.data.attributes];
                                                    next[idx] = { ...next[idx], name: e.target.value };
                                                    form.setData('attributes', next);
                                                }}
                                                className={inputClass}
                                                placeholder="Name"
                                            />
                                            <input
                                                value={attr.value}
                                                onChange={(e) => {
                                                    const next = [...form.data.attributes];
                                                    next[idx] = { ...next[idx], value: e.target.value };
                                                    form.setData('attributes', next);
                                                }}
                                                className={inputClass}
                                                placeholder="Value"
                                            />
                                            <button
                                                type="button"
                                                className={secondaryButtonClass}
                                                onClick={() =>
                                                    form.setData(
                                                        'attributes',
                                                        form.data.attributes.filter((_, i) => i !== idx),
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
                                            form.setData('attributes', [
                                                ...form.data.attributes,
                                                { name: '', value: '' },
                                            ])
                                        }
                                    >
                                        Add attribute
                                    </button>
                                </div>
                            </FormField>
                        </div>
                    </FormSection>

                    <FormSection id="visibility" title="Visibility" description="Control where this product appears.">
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

            {form.data.product_type === 'configurable' && (
                <FormSection
                    id="variants"
                    title="Variants"
                    description="Each variant has its own price, stock and SKU. Options is a JSON object of attribute codes and values."
                >
                    <div className="space-y-4">
                        {variantRows.map((row, idx) => (
                            <div
                                key={idx}
                                className="grid gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] p-4 md:grid-cols-2 xl:grid-cols-4"
                            >
                                <FormField label="Variant name" required>
                                    <input
                                        value={row.name}
                                        onChange={(e) => updateVariant(idx, { name: e.target.value })}
                                        className={inputClass}
                                        placeholder="Red / Medium"
                                    />
                                </FormField>
                                <FormField label="SKU">
                                    <input
                                        value={row.sku}
                                        onChange={(e) => updateVariant(idx, { sku: e.target.value })}
                                        className={inputClass}
                                        placeholder="SKU-001-RED-M"
                                    />
                                </FormField>
                                <FormField label="Price" required>
                                    <input
                                        inputMode="decimal"
                                        value={row.price}
                                        onChange={(e) => updateVariant(idx, { price: e.target.value })}
                                        className={inputClass}
                                        placeholder="0.00"
                                    />
                                </FormField>
                                <FormField label="Compare-at price">
                                    <input
                                        inputMode="decimal"
                                        value={row.compare_at_price}
                                        onChange={(e) => updateVariant(idx, { compare_at_price: e.target.value })}
                                        className={inputClass}
                                        placeholder="0.00"
                                    />
                                </FormField>
                                <FormField label="Stock" required>
                                    <input
                                        type="number"
                                        min={0}
                                        value={row.stock}
                                        onChange={(e) => updateVariant(idx, { stock: Number(e.target.value) })}
                                        className={inputClass}
                                    />
                                </FormField>
                                <FormField label="Image URL">
                                    <input
                                        value={row.image_url}
                                        onChange={(e) => updateVariant(idx, { image_url: e.target.value })}
                                        className={inputClass}
                                        placeholder="https://..."
                                    />
                                </FormField>
                                <FormField label="Options (JSON)">
                                    <input
                                        value={row.options}
                                        onChange={(e) => updateVariant(idx, { options: e.target.value })}
                                        className={inputClass}
                                        placeholder='{"color":"red"}'
                                    />
                                </FormField>
                                <div className="flex items-end gap-3 pb-1">
                                    <label className="flex cursor-pointer items-center gap-2 text-sm">
                                        <input
                                            type="checkbox"
                                            className="h-4 w-4 accent-[var(--color-moss)]"
                                            checked={row.is_active}
                                            onChange={(e) => updateVariant(idx, { is_active: e.target.checked })}
                                        />
                                        Active
                                    </label>
                                    <button
                                        type="button"
                                        className={secondaryButtonClass}
                                        onClick={() => setVariantRows((rows) => rows.filter((_, i) => i !== idx))}
                                    >
                                        Remove
                                    </button>
                                </div>
                            </div>
                        ))}
                        {(form.errors as Record<string, string | undefined>).variants && (
                            <p className="text-xs text-danger">
                                {(form.errors as Record<string, string | undefined>).variants}
                            </p>
                        )}
                        {isEdit && configurableAttributes.length > 0 && (
                            <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface p-4">
                                <p className="text-sm font-medium">Generate from attributes</p>
                                <p className="mt-1 text-xs text-[var(--color-muted)]">
                                    Creates every combination of the selected attributes' options. Existing variants are
                                    kept. Save other changes first — generating reloads this page.
                                </p>
                                <div className="mt-3 flex flex-wrap gap-3">
                                    {configurableAttributes.map((attribute) => (
                                        <label
                                            key={attribute.id}
                                            className="flex cursor-pointer items-center gap-2 text-sm"
                                        >
                                            <input
                                                type="checkbox"
                                                className="h-4 w-4 accent-[var(--color-moss)]"
                                                checked={builderAttributeIds.includes(attribute.id)}
                                                onChange={(e) =>
                                                    setBuilderAttributeIds((ids) =>
                                                        e.target.checked
                                                            ? [...ids, attribute.id]
                                                            : ids.filter((id) => id !== attribute.id),
                                                    )
                                                }
                                            />
                                            {attribute.name} ({attribute.options.length} options)
                                        </label>
                                    ))}
                                </div>
                                <button
                                    type="button"
                                    className={`${secondaryButtonClass} mt-3`}
                                    disabled={builderAttributeIds.length === 0}
                                    onClick={generateVariants}
                                >
                                    Generate variants
                                </button>
                            </div>
                        )}
                        <button
                            type="button"
                            className={secondaryButtonClass}
                            onClick={() =>
                                setVariantRows((rows) => [
                                    ...rows,
                                    {
                                        id: null,
                                        sku: '',
                                        name: '',
                                        price: '',
                                        compare_at_price: '',
                                        stock: 0,
                                        image_url: '',
                                        options: '',
                                        is_active: true,
                                    },
                                ])
                            }
                        >
                            Add variant
                        </button>
                    </div>
                </FormSection>
            )}

            {(form.data.product_type === 'grouped' || form.data.product_type === 'bundle') && (
                <FormSection
                    id="components"
                    title={form.data.product_type === 'grouped' ? 'Grouped items' : 'Bundle contents'}
                    description={
                        form.data.product_type === 'grouped'
                            ? 'Customers choose quantities of these items; each is added to the cart separately.'
                            : 'Sold as one line at the bundle price; component stock is reserved per bundle.'
                    }
                >
                    <div className="space-y-3">
                        {componentRows.map((row, idx) => (
                            <div key={idx} className="grid gap-3 md:grid-cols-[1fr_120px_auto_auto] md:items-end">
                                <FormField label="Product" required>
                                    <select
                                        value={row.component_product_id}
                                        onChange={(e) =>
                                            setComponentRows((rows) =>
                                                rows.map((r, i) =>
                                                    i === idx
                                                        ? { ...r, component_product_id: Number(e.target.value) }
                                                        : r,
                                                ),
                                            )
                                        }
                                        className={`${inputClass} bg-surface`}
                                    >
                                        <option value={0}>Choose a product</option>
                                        {allProducts.map((option) => (
                                            <option key={option.id} value={option.id}>
                                                {option.name}
                                            </option>
                                        ))}
                                    </select>
                                </FormField>
                                <FormField label="Quantity" required>
                                    <input
                                        type="number"
                                        min={1}
                                        value={row.quantity}
                                        onChange={(e) =>
                                            setComponentRows((rows) =>
                                                rows.map((r, i) =>
                                                    i === idx ? { ...r, quantity: Number(e.target.value) } : r,
                                                ),
                                            )
                                        }
                                        className={inputClass}
                                    />
                                </FormField>
                                <label className="flex cursor-pointer items-center gap-2 pb-3 text-sm">
                                    <input
                                        type="checkbox"
                                        className="h-4 w-4 accent-[var(--color-moss)]"
                                        checked={row.is_required}
                                        onChange={(e) =>
                                            setComponentRows((rows) =>
                                                rows.map((r, i) =>
                                                    i === idx ? { ...r, is_required: e.target.checked } : r,
                                                ),
                                            )
                                        }
                                    />
                                    Required
                                </label>
                                <button
                                    type="button"
                                    className={`${secondaryButtonClass} mb-1`}
                                    onClick={() => setComponentRows((rows) => rows.filter((_, i) => i !== idx))}
                                >
                                    Remove
                                </button>
                            </div>
                        ))}
                        {(form.errors as Record<string, string | undefined>).components && (
                            <p className="text-xs text-danger">
                                {(form.errors as Record<string, string | undefined>).components}
                            </p>
                        )}
                        <button
                            type="button"
                            className={secondaryButtonClass}
                            onClick={() =>
                                setComponentRows((rows) => [
                                    ...rows,
                                    { component_product_id: 0, quantity: 1, is_required: true },
                                ])
                            }
                        >
                            Add item
                        </button>
                    </div>
                </FormSection>
            )}

            {form.data.product_type === 'downloadable' && (
                <FormSection
                    id="downloads"
                    title="Downloadable files"
                    description="Customers get access after payment or manual confirmation, up to the download limit."
                >
                    <div className="space-y-3">
                        {downloadRows.map((row, idx) => (
                            <div key={idx} className="grid gap-3 md:grid-cols-[1fr_1.4fr_140px_auto] md:items-end">
                                <FormField label="File name" required>
                                    <input
                                        value={row.name}
                                        onChange={(e) =>
                                            setDownloadRows((rows) =>
                                                rows.map((r, i) => (i === idx ? { ...r, name: e.target.value } : r)),
                                            )
                                        }
                                        className={inputClass}
                                        placeholder="Ebook PDF"
                                    />
                                </FormField>
                                <FormField label="File URL" required>
                                    <input
                                        value={row.url}
                                        onChange={(e) =>
                                            setDownloadRows((rows) =>
                                                rows.map((r, i) => (i === idx ? { ...r, url: e.target.value } : r)),
                                            )
                                        }
                                        className={inputClass}
                                        placeholder="https://..."
                                    />
                                </FormField>
                                <FormField label="Download limit" hint="Blank = unlimited">
                                    <input
                                        type="number"
                                        min={1}
                                        value={row.downloads_limit}
                                        onChange={(e) =>
                                            setDownloadRows((rows) =>
                                                rows.map((r, i) =>
                                                    i === idx
                                                        ? {
                                                              ...r,
                                                              downloads_limit:
                                                                  e.target.value === '' ? '' : Number(e.target.value),
                                                          }
                                                        : r,
                                                ),
                                            )
                                        }
                                        className={inputClass}
                                    />
                                </FormField>
                                <button
                                    type="button"
                                    className={`${secondaryButtonClass} mb-1`}
                                    onClick={() => setDownloadRows((rows) => rows.filter((_, i) => i !== idx))}
                                >
                                    Remove
                                </button>
                            </div>
                        ))}
                        <button
                            type="button"
                            className={secondaryButtonClass}
                            onClick={() =>
                                setDownloadRows((rows) => [...rows, { name: '', url: '', downloads_limit: '' }])
                            }
                        >
                            Add file
                        </button>
                    </div>
                </FormSection>
            )}

            {form.data.product_type === 'booking' && (
                <FormSection
                    id="booking"
                    title="Booking schedule"
                    description="Slots, capacity and blackout dates are managed with the other bookings."
                >
                    <p className="text-sm leading-6 text-[var(--color-muted)]">
                        Save this product first, then set its weekly schedule, slot length, capacity and blackout dates
                        under{' '}
                        <Link
                            href="/admin/bookings?tab=schedules"
                            className="text-[var(--color-moss)] underline underline-offset-4"
                        >
                            Bookings → Schedules & blackouts
                        </Link>
                        . Customers pick a slot on the product page; seats are reserved at checkout.
                    </p>
                </FormSection>
            )}

            <PlatformFields
                channels={channels}
                locales={locales}
                channelIds={channelIds}
                translations={translations}
                onChannelIds={setChannelIds}
                onTranslations={setTranslations}
            />
            <FormSection
                id="relations"
                title="Related products"
                description="Related and up-sell show on the product page; cross-sell shows in the cart."
            >
                <div className="space-y-3">
                    {relationRows.map((row, idx) => (
                        <div key={idx} className="grid gap-3 md:grid-cols-[1fr_180px_auto] md:items-end">
                            <FormField label="Product" required>
                                <select
                                    value={row.related_product_id}
                                    onChange={(e) =>
                                        setRelationRows((rows) =>
                                            rows.map((r, i) =>
                                                i === idx ? { ...r, related_product_id: Number(e.target.value) } : r,
                                            ),
                                        )
                                    }
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value={0}>Choose a product</option>
                                    {allProducts.map((option) => (
                                        <option key={option.id} value={option.id}>
                                            {option.name}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Relation" required>
                                <select
                                    value={row.kind}
                                    onChange={(e) =>
                                        setRelationRows((rows) =>
                                            rows.map((r, i) => (i === idx ? { ...r, kind: e.target.value } : r)),
                                        )
                                    }
                                    className={`${inputClass} bg-surface`}
                                >
                                    <option value="related">Related</option>
                                    <option value="up_sell">Up-sell</option>
                                    <option value="cross_sell">Cross-sell</option>
                                </select>
                            </FormField>
                            <button
                                type="button"
                                className={`${secondaryButtonClass} mb-1`}
                                onClick={() => setRelationRows((rows) => rows.filter((_, i) => i !== idx))}
                            >
                                Remove
                            </button>
                        </div>
                    ))}
                    {(form.errors as Record<string, string | undefined>).relations && (
                        <p className="text-xs text-danger">
                            {(form.errors as Record<string, string | undefined>).relations}
                        </p>
                    )}
                    <button
                        type="button"
                        className={secondaryButtonClass}
                        onClick={() => setRelationRows((rows) => [...rows, { related_product_id: 0, kind: 'related' }])}
                    >
                        Add relation
                    </button>
                </div>
            </FormSection>

            <div className="sticky bottom-3 z-20 space-y-2">
                {errorEntries.length > 0 && (
                    <div
                        role="alert"
                        className="rounded-[2px] border border-danger-line bg-danger-soft px-4 py-3 text-sm"
                    >
                        <p className="font-medium text-danger">
                            {errorEntries.length} {errorEntries.length === 1 ? 'field needs' : 'fields need'} attention
                        </p>
                        <div className="mt-1.5 flex flex-wrap gap-x-4 gap-y-1">
                            {errorEntries.map(([field, message]) => (
                                <button
                                    key={field}
                                    type="button"
                                    onClick={() => jumpTo(sectionFor(field))}
                                    className="text-left text-danger underline underline-offset-4"
                                >
                                    {field.replace(/_/g, ' ')}: {message}
                                </button>
                            ))}
                        </div>
                    </div>
                )}
                <div className={`${cardClass} flex flex-nowrap items-center gap-2 p-3 shadow-lg sm:gap-3 sm:p-4`}>
                    <span className="inline-flex shrink-0 items-center gap-1.5 text-xs whitespace-nowrap text-[var(--color-muted)] sm:gap-2 sm:text-sm">
                        <span className={`h-2 w-2 rounded-full ${isDirty ? 'bg-warning' : 'bg-[var(--color-moss)]'}`} />
                        {form.processing ? 'Saving…' : isDirty ? 'Unsaved changes' : 'No changes yet'}
                    </span>
                    <span className="flex-1" />
                    <Link href="/admin/products" className={`${secondaryButtonClass} shrink-0 px-3 sm:px-4`}>
                        Cancel
                    </Link>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className={`${primaryButtonClass} shrink-0 px-3 whitespace-nowrap sm:px-5`}
                    >
                        {form.processing ? 'Saving...' : isEdit ? 'Save changes' : 'Create product'}
                    </button>
                </div>
            </div>
        </form>
    );
}
