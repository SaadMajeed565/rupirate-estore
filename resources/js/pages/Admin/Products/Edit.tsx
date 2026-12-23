import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { dangerButtonClass } from '../../../components/admin/FormField';
import ProductForm from '../../../components/admin/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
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
} from '../../../types';

type Props = {
    product: Product;
    categories: Category[];
    brands?: Brand[];
    families?: AttributeFamily[];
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

export default function EditProduct({
    product,
    categories,
    brands = [],
    families = [],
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
    channelIds = [],
    translations = [],
}: Props) {
    return (
        <AdminLayout title="Edit product" active="products">
            <Head title={`Edit ${product.name}`} />
            <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
                <Link
                    href="/admin/products"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to products
                    </span>
                </Link>
                <button
                    type="button"
                    onClick={() => {
                        if (confirm(`Delete "${product.name}"? This cannot be undone.`)) {
                            router.delete(`/admin/products/${product.slug}`);
                        }
                    }}
                    className={dangerButtonClass}
                >
                    Delete product
                </button>
            </div>
            <ProductForm
                categories={categories}
                brands={brands}
                families={families}
                product={product}
                images={images}
                attributes={attributes}
                variants={variants}
                relations={relations}
                components={components}
                downloads={downloads}
                allProducts={allProducts}
                configurableAttributes={configurableAttributes}
                channels={channels}
                locales={locales}
                taxCategories={taxCategories}
                channelIds={channelIds}
                translations={translations}
            />
        </AdminLayout>
    );
}
