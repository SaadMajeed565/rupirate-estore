import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import ProductForm from '../../../components/admin/ProductForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Brand, Category } from '../../../types';

export default function CreateProduct({ categories, brands = [] }: { categories: Category[]; brands?: Brand[] }) {
    return (
        <AdminLayout title="New product" active="products">
            <Head title="New product" />
            <div className="mb-5">
                <Link href="/admin/products" className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]">
                    <span className="inline-flex items-center gap-1.5"><ArrowLeft size={15} strokeWidth={1.8} />Back to products</span>
                </Link>
            </div>
            <ProductForm categories={categories} brands={brands} />
        </AdminLayout>
    );
}
