import { Head, router, useForm } from '@inertiajs/react';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type ProductOption = { id: number; name: string };
type Schedule = { id: number; product_id: number; weekday: number; start_time: string; end_time: string; slot_duration_minutes: number; capacity: number; is_active: boolean };
type Blackout = { id: number; product_id: number; date: string; reason?: string | null };
type Booking = { id: number; product_name: string; customer_name: string; customer_email: string; slot_date: string; start_time: string; end_time: string; quantity: number; status: string; order_id?: number | null };

const weekdays = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];

export default function AdminBookings({ products, schedules, blackouts, bookings }: { products: ProductOption[]; schedules: Schedule[]; blackouts: Blackout[]; bookings: Booking[] }) {
    const scheduleForm = useForm({ product_id: products[0]?.id ?? 0, weekday: 1, start_time: '09:00', end_time: '17:00', slot_duration_minutes: 60, capacity: 10 });
    const blackoutForm = useForm({ product_id: products[0]?.id ?? 0, date: '', reason: '' });
    const productName = (id: number) => products.find((p) => p.id === id)?.name ?? `#${id}`;

    return (
        <AdminLayout title="Bookings" active="extensions-bookings">
            <Head title="Admin Bookings" />
            <div className="grid gap-6 xl:grid-cols-2">
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Schedule templates</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Weekly windows split into slots by duration, each with its own seat capacity.</p>
                    <form
                        className="mt-4 grid grid-cols-2 gap-3"
                        onSubmit={(e) => {
                            e.preventDefault();
                            scheduleForm.post('/admin/extensions/schedules', { preserveScroll: true });
                        }}
                    >
                        <select value={scheduleForm.data.product_id} onChange={(e) => scheduleForm.setData('product_id', Number(e.target.value))} className={selectClass}>
                            {products.map((p) => (
                                <option key={p.id} value={p.id}>{p.name}</option>
                            ))}
                        </select>
                        <select value={scheduleForm.data.weekday} onChange={(e) => scheduleForm.setData('weekday', Number(e.target.value))} className={selectClass}>
                            {weekdays.map((day, index) => (
                                <option key={day} value={index + 1}>{day}</option>
                            ))}
                        </select>
                        <input type="time" value={scheduleForm.data.start_time} onChange={(e) => scheduleForm.setData('start_time', e.target.value)} className={inputClass} />
                        <input type="time" value={scheduleForm.data.end_time} onChange={(e) => scheduleForm.setData('end_time', e.target.value)} className={inputClass} />
                        <label className="text-xs text-[var(--color-muted)]">
                            Slot minutes
                            <input type="number" min={5} value={scheduleForm.data.slot_duration_minutes} onChange={(e) => scheduleForm.setData('slot_duration_minutes', Number(e.target.value))} className={inputClass} />
                        </label>
                        <label className="text-xs text-[var(--color-muted)]">
                            Capacity per slot
                            <input type="number" min={1} value={scheduleForm.data.capacity} onChange={(e) => scheduleForm.setData('capacity', Number(e.target.value))} className={inputClass} />
                        </label>
                        <button type="submit" className={`${primaryButtonClass} col-span-2`} disabled={products.length === 0}>
                            Add schedule
                        </button>
                    </form>
                    {products.length === 0 && <p className="mt-3 text-sm text-[var(--color-muted)]">Create a product with type “booking” first.</p>}
                    <ul className="mt-4">
                        {schedules.map((schedule) => (
                            <li key={schedule.id} className="flex items-center justify-between gap-3 border-t border-[var(--color-line)] py-3 text-sm">
                                <span>
                                    {productName(schedule.product_id)} · {weekdays[schedule.weekday - 1]} {schedule.start_time}–{schedule.end_time} · {schedule.slot_duration_minutes} min · capacity {schedule.capacity}
                                </span>
                                <button type="button" onClick={() => router.delete(`/admin/extensions/schedules/${schedule.id}`, { preserveScroll: true })} className="text-[var(--color-clay)]">
                                    Remove
                                </button>
                            </li>
                        ))}
                    </ul>
                </div>

                <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Blackout dates</h2>
                    <form
                        className="mt-4 grid grid-cols-2 gap-3"
                        onSubmit={(e) => {
                            e.preventDefault();
                            blackoutForm.post('/admin/extensions/blackouts', { preserveScroll: true });
                        }}
                    >
                        <select value={blackoutForm.data.product_id} onChange={(e) => blackoutForm.setData('product_id', Number(e.target.value))} className={selectClass}>
                            {products.map((p) => (
                                <option key={p.id} value={p.id}>{p.name}</option>
                            ))}
                        </select>
                        <input type="date" value={blackoutForm.data.date} onChange={(e) => blackoutForm.setData('date', e.target.value)} className={inputClass} />
                        <input value={blackoutForm.data.reason} onChange={(e) => blackoutForm.setData('reason', e.target.value)} placeholder="Reason (optional)" className={`${inputClass} col-span-2`} />
                        <button type="submit" className={`${primaryButtonClass} col-span-2`} disabled={products.length === 0}>
                            Add blackout
                        </button>
                    </form>
                    <ul className="mt-4">
                        {blackouts.map((blackout) => (
                            <li key={blackout.id} className="flex items-center justify-between gap-3 border-t border-[var(--color-line)] py-3 text-sm">
                                <span>
                                    {productName(blackout.product_id)} · {blackout.date}
                                    {blackout.reason ? ` · ${blackout.reason}` : ''}
                                </span>
                                <button type="button" onClick={() => router.delete(`/admin/extensions/blackouts/${blackout.id}`, { preserveScroll: true })} className="text-[var(--color-clay)]">
                                    Remove
                                </button>
                            </li>
                        ))}
                    </ul>
                </div>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Bookings calendar</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Newest slot dates first.</p>
                </div>
                <ul>
                    {bookings.map((booking) => (
                        <li key={booking.id} className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0">
                            <span>
                                <strong>{booking.slot_date}</strong> {booking.start_time}–{booking.end_time} · {booking.product_name} · {booking.customer_name} ({booking.customer_email}) · {booking.quantity} seat{booking.quantity === 1 ? '' : 's'}
                            </span>
                            <span className="flex items-center gap-2">
                                <span className="text-[var(--color-muted)]">{booking.status}</span>
                                {booking.status !== 'cancelled' && booking.status !== 'completed' && (
                                    <>
                                        <button type="button" onClick={() => router.post(`/admin/extensions/bookings/${booking.id}`, { status: 'completed' }, { preserveScroll: true })} className="text-[var(--color-moss)]">
                                            Complete
                                        </button>
                                        <button type="button" onClick={() => router.post(`/admin/extensions/bookings/${booking.id}`, { status: 'cancelled' }, { preserveScroll: true })} className="text-[var(--color-clay)]">
                                            Cancel
                                        </button>
                                    </>
                                )}
                            </span>
                        </li>
                    ))}
                    {bookings.length === 0 && <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No bookings yet.</li>}
                </ul>
            </div>
        </AdminLayout>
    );
}
