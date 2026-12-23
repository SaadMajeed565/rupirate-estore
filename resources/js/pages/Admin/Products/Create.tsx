import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import ProductForm from '../../../components/admin/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type {
    AttributeFamily,
    Brand,
    Category,
    Channel,
    ConfigurableAttribute,
    ProductOption,
    StoreLocale,
    TaxCategory,
} from '../../../types';

export default function CreateProduct({
    categories,
    brands = [],
    families = [],
    allProducts = [],
    configurableAttributes = [],
    channels = [],
    locales = [],
    taxCategories = [],
}: {
    categories: Category[];
    brands?: Brand[];
    families?: AttributeFamily[];
    allProducts?: ProductOption[];
    configurableAttributes?: ConfigurableAttribute[];
    channels?: Channel[];
    locales?: StoreLocale[];
    taxCategories?: TaxCategory[];
}) {
    return (
        <AdminLayout title="New product" active="products">
            <Head title="New product" />
            <div className="mb-5">
                <Link
                    href="/admin/products"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to products
                    </span>
                </Link>
            </div>
            <ProductForm
                categories={categories}
                brands={brands}
                families={families}
                allProducts={allProducts}
                configurableAttributes={configurableAttributes}
                channels={channels}
                locales={locales}
                taxCategories={taxCategories}
            />
        </AdminLayout>
    );
}
