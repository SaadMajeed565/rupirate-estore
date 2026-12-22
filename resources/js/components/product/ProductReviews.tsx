import { Link, router, type InertiaFormProps } from '@inertiajs/react';
import type { Product, ProductReview, RatingSummary } from '../../types';

export type ReviewFormData = { rating: number; title: string; body: string };

export function ProductReviews({
    rating,
    reviews,
    signedIn,
    product,
    reviewForm,
}: {
    rating?: RatingSummary;
    reviews: ProductReview[];
    signedIn: boolean;
    product: Product;
    reviewForm: InertiaFormProps<ReviewFormData>;
}) {
    return (
        <section className="border-t border-[var(--color-line)]">
            <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                <h2 className="font-serif text-4xl tracking-tight">Reviews</h2>
                {rating && rating.count > 0 ? (
                    <p className="mt-3 text-sm text-[var(--color-muted)]">
                        Average <span className="text-warning">{'★'.repeat(Math.round(rating.average))}</span>{' '}
                        {rating.average.toFixed(1)} from {rating.count} review{rating.count === 1 ? '' : 's'}
                    </p>
                ) : (
                    <p className="mt-3 text-sm text-[var(--color-muted)]">
                        No reviews yet. Be the first to review this product.
                    </p>
                )}
                <div className="mt-10 grid gap-10 lg:grid-cols-[1fr_380px]">
                    <ul className="space-y-6">
                        {reviews.map((review) => (
                            <li key={review.id} className="border-b border-[var(--color-line)] pb-6">
                                <div className="flex flex-wrap items-center gap-3">
                                    <span className="text-warning">
                                        {'★'.repeat(review.rating)}
                                        {'☆'.repeat(5 - review.rating)}
                                    </span>
                                    <span className="font-medium">{review.title || 'Review'}</span>
                                    {review.is_verified_purchase && (
                                        <span className="rounded-full bg-success-soft px-2 py-0.5 text-[10px] font-medium tracking-wide text-success uppercase">
                                            Verified purchase
                                        </span>
                                    )}
                                </div>
                                <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">{review.body}</p>
                                <div className="mt-3 flex items-center gap-4 text-xs text-[var(--color-muted)]">
                                    <span>{review.author_name}</span>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(`/reviews/${review.id}/helpful`, {}, { preserveScroll: true })
                                        }
                                        className="underline hover:text-[var(--color-ink)]"
                                    >
                                        Helpful ({review.helpful_count})
                                    </button>
                                </div>
                            </li>
                        ))}
                    </ul>
                    <div className="h-fit rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                        <h3 className="font-serif text-2xl tracking-tight">Write a review</h3>
                        {signedIn ? (
                            <form
                                className="mt-4 space-y-4"
                                onSubmit={(e) => {
                                    e.preventDefault();
                                    reviewForm.post(`/products/${product.slug}/reviews`, {
                                        preserveScroll: true,
                                        onSuccess: () => reviewForm.reset('title', 'body'),
                                    });
                                }}
                            >
                                <label className="block text-sm">
                                    <span className="mb-1.5 block text-[var(--color-muted)]">Rating</span>
                                    <select
                                        value={reviewForm.data.rating}
                                        onChange={(e) => reviewForm.setData('rating', Number(e.target.value))}
                                        className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5"
                                    >
                                        {[5, 4, 3, 2, 1].map((value) => (
                                            <option key={value} value={value}>
                                                {'★'.repeat(value)} ({value})
                                            </option>
                                        ))}
                                    </select>
                                </label>
                                <label className="block text-sm">
                                    <span className="mb-1.5 block text-[var(--color-muted)]">Title</span>
                                    <input
                                        value={reviewForm.data.title}
                                        onChange={(e) => reviewForm.setData('title', e.target.value)}
                                        className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5"
                                    />
                                </label>
                                <label className="block text-sm">
                                    <span className="mb-1.5 block text-[var(--color-muted)]">Your review</span>
                                    <textarea
                                        required
                                        rows={4}
                                        value={reviewForm.data.body}
                                        onChange={(e) => reviewForm.setData('body', e.target.value)}
                                        className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5"
                                    />
                                    {reviewForm.errors.body && (
                                        <p className="mt-1 text-xs text-danger">{reviewForm.errors.body}</p>
                                    )}
                                </label>
                                <button
                                    type="submit"
                                    disabled={reviewForm.processing}
                                    className="w-full rounded-[2px] bg-[var(--color-ink)] px-5 py-3 text-sm font-medium text-white disabled:opacity-60"
                                >
                                    Submit review
                                </button>
                                <p className="text-xs text-[var(--color-muted)]">Reviews appear after moderation.</p>
                            </form>
                        ) : (
                            <p className="mt-3 text-sm leading-6 text-[var(--color-muted)]">
                                <Link href="/login" className="underline">
                                    Sign in
                                </Link>{' '}
                                to write a review.
                            </p>
                        )}
                    </div>
                </div>
            </div>
        </section>
    );
}
