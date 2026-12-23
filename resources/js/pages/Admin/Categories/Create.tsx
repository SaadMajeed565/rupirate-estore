import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import CategoryForm from '../../../components/admin/CategoryForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, Channel, StoreLocale } from '../../../types';

export default function CreateCategory({
    categories = [],
    channels = [],
    locales = [],
}: {
    categories?: Category[];
    channels?: Channel[];
    locales?: StoreLocale[];
}) {
    return (
        <AdminLayout title="New category" active="categories">
            <Head title="New category" />
            <div className="mb-5">
                <Link
                    href="/admin/categories"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to categories
                    </span>
                </Link>
            </div>
            <CategoryForm categories={categories} channels={channels} locales={locales} />
        </AdminLayout>
    );
}
