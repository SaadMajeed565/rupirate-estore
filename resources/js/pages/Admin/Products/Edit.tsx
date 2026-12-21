import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { dangerButtonClass } from '../../../components/admin/FormField';
import ProductForm from '../../../components/admin/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Brand, Category, Product, ProductAttribute, ProductImage } from '../../../types';

type Props = { product: Product; categories: Category[]; brands?: Brand[]; images?: ProductImage[]; attributes?: ProductAttribute[] };

export default function EditProduct({ product, categories, brands = [], images = [], attributes = [] }: Props) {
    return (
        <AdminLayout title="Edit product" active="products">
            <Head title={`Edit ${product.name}`} />
            <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
                <Link href="/admin/products" className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]">
                    <span className="inline-flex items-center gap-1.5"><ArrowLeft size={15} strokeWidth={1.8} />Back to products</span>
                </Link>
                <button type="button" onClick={() => { if (confirm(`Delete "${product.name}"? This cannot be undone.`)) { router.delete(`/admin/products/${product.slug}`); } }} className={dangerButtonClass}>Delete product</button>
            </div>
            <ProductForm categories={categories} brands={brands} product={product} images={images} attributes={attributes} />
        </AdminLayout>
    );
}
