import { Link, router } from '@inertiajs/react';
import { formatDateShort } from '../../lib/date';

type Booking = {
    id: number;
    product_name: string;
    slot_date: string;
    start_time: string;
    end_time: string;
    quantity: number;
    status: string;
    order_id?: number | null;
};

export function BookingsSection({ bookings }: { bookings: Booking[] }) {
    return (
        <>
            {bookings.length === 0 ? (
                <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-8 py-16 text-center">
                    <p className="font-serif text-3xl tracking-tight">No bookings yet.</p>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Bookable products you reserve will appear here with their date and time.
                    </p>
                    <Link
                        href="/products"
                        className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white"
                    >
                        Start shopping
                    </Link>
                </div>
            ) : (
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <ul>
                        {bookings.map((booking) => (
                            <li
                                key={booking.id}
                                className="flex flex-wrap items-center justify-between gap-4 border-t border-[var(--color-line)] px-6 py-4 first:border-t-0"
                            >
                                <div>
                                    <p className="font-medium text-[var(--color-ink)]">{booking.product_name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                        {formatDateShort(booking.slot_date)} · {booking.start_time}–{booking.end_time} ·{' '}
                                        {booking.quantity} seat{booking.quantity === 1 ? '' : 's'} · {booking.status}
                                    </p>
                                </div>
                                {(booking.status === 'reserved' || booking.status === 'confirmed') && (
                                    <button
                                        type="button"
                                        onClick={() => router.post(`/account/bookings/${booking.id}/cancel`)}
                                        className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm hover:border-[var(--color-clay)] hover:text-[var(--color-clay)]"
                                    >
                                        Cancel booking
                                    </button>
                                )}
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </>
    );
}
