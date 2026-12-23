import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import CategoryForm from '../../../components/admin/CategoryForm';
import { dangerButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, Channel, StoreLocale, Translation } from '../../../types';

type Props = {
    category: Category;
    categories?: Category[];
    productCount?: number;
    channels?: Channel[];
    locales?: StoreLocale[];
    channelIds?: number[];
    translations?: Translation[];
};

export default function EditCategory({
    category,
    categories = [],
    productCount = 0,
    channels = [],
    locales = [],
    channelIds = [],
    translations = [],
}: Props) {
    return (
        <AdminLayout title="Edit category" active="categories">
            <Head title={`Edit ${category.name}`} />
            <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
                <Link
                    href="/admin/categories"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to categories
                    </span>
                </Link>
                <button
                    type="button"
                    disabled={productCount > 0}
                    title={productCount > 0 ? 'Move or delete this category’s products first' : 'Delete category'}
                    onClick={() => {
                        if (confirm(`Delete "${category.name}"?`)) {
                            router.delete(`/admin/categories/${category.slug}`);
                        }
                    }}
                    className={`${dangerButtonClass} disabled:cursor-not-allowed disabled:opacity-40`}
                >
                    Delete category
                </button>
            </div>
            <CategoryForm
                category={category}
                categories={categories}
                productCount={productCount}
                channels={channels}
                locales={locales}
                channelIds={channelIds}
                translations={translations}
            />
        </AdminLayout>
    );
}
