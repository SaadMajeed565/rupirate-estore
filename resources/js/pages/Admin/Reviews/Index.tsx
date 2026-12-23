import { Link, router } from '@inertiajs/react';
import DataGrid from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { ProductReview } from '../../../types';

type Props = { reviews: ProductReview[]; filters: { status: string } };

const tabs = ['pending', 'approved', 'rejected'];

export default function Index({ reviews, filters }: Props) {
    function moderate(review: ProductReview, status: string) {
        router.post(`/admin/reviews/${review.id}`, { status }, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/reviews/bulk', { action, ids }, { preserveScroll: true });

    return (
        <AdminLayout title="Reviews" active="reviews">
            <div className="mb-6">
                <h2 className="font-serif text-2xl">Product reviews</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    New reviews wait here. Only approved reviews show on the storefront and count toward ratings.
                </p>
            </div>
            <div className="mb-4 flex gap-2">
                {tabs.map((tab) => (
                    <Link
                        key={tab}
                        href={`/admin/reviews?status=${tab}`}
                        className={`rounded-full border px-4 py-1.5 text-sm capitalize ${filters.status === tab ? 'border-[var(--color-ink)] bg-[var(--color-ink)] text-white' : 'border-[var(--color-line)] bg-surface'}`}
                    >
                        {tab}
                    </Link>
                ))}
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-reviews"
                    rows={reviews}
                    rowId={(review) => review.id}
                    pageSize={15}
                    searchText={(r) => `${r.title || ''} ${r.body} ${r.author_name} ${r.product_name || ''}`}
                    searchPlaceholder="Search reviews..."
                    emptyTitle={`No ${filters.status} reviews`}
                    massActions={[
                        { value: 'approve', label: 'Approve selected', run: bulk('approve') },
                        { value: 'reject', label: 'Reject selected', run: bulk('reject') },
                        {
                            value: 'delete',
                            label: 'Delete selected',
                            confirm: 'Delete {count} selected reviews?',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'review',
                            label: 'Review',
                            sortValue: (r) => r.title || 'Review',
                            render: (r) => (
                                <div className="max-w-xl">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="text-warning">
                                            {'★'.repeat(r.rating)}
                                            {'☆'.repeat(5 - r.rating)}
                                        </span>
                                        <span className="font-medium">{r.title || 'Review'}</span>
                                        {r.is_verified_purchase && (
                                            <StatusBadge tone="moss">Verified purchase</StatusBadge>
                                        )}
                                    </div>
                                    <p className="mt-1.5 text-sm leading-6 text-[var(--color-muted)]">{r.body}</p>
                                </div>
                            ),
                        },
                        {
                            key: 'rating',
                            label: 'Rating',
                            sortValue: (r) => r.rating,
                            render: (r) => <span>{r.rating} / 5</span>,
                        },
                        {
                            key: 'author',
                            label: 'Author',
                            sortValue: (r) => r.author_name,
                            render: (r) => <span>{r.author_name}</span>,
                        },
                        {
                            key: 'product',
                            label: 'Product',
                            sortValue: (r) => r.product_name || '',
                            render: (r) =>
                                r.product_name ? (
                                    <Link href={`/products/${r.product_slug}`} className="underline">
                                        {r.product_name}
                                    </Link>
                                ) : (
                                    <span className="text-[var(--color-muted)]">—</span>
                                ),
                        },
                        {
                            key: 'helpful',
                            label: 'Helpful',
                            sortValue: (r) => r.helpful_count,
                            render: (r) => <span className="text-[var(--color-muted)]">{r.helpful_count}</span>,
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (r) => (
                                <div className="flex justify-end gap-2">
                                    {r.status !== 'approved' && (
                                        <button
                                            type="button"
                                            onClick={() => moderate(r, 'approved')}
                                            className={secondaryButtonClass}
                                        >
                                            Approve
                                        </button>
                                    )}
                                    {r.status !== 'rejected' && (
                                        <button
                                            type="button"
                                            onClick={() => moderate(r, 'rejected')}
                                            className={secondaryButtonClass}
                                        >
                                            Reject
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() =>
                                            confirm('Delete this review?') &&
                                            router.delete(`/admin/reviews/${r.id}`, { preserveScroll: true })
                                        }
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
            </div>
        </AdminLayout>
    );
}
