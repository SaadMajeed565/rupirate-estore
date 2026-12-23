import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import CouponForm from '../../../components/admin/CouponForm';
import { dangerButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Coupon } from '../../../types';

export default function EditCoupon({ coupon }: { coupon: Coupon }) {
    return (
        <AdminLayout title="Edit coupon" active="promotions">
            <Head title={`Edit ${coupon.code}`} />
            <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
                <Link
                    href="/admin/promotions?tab=coupons"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to coupons
                    </span>
                </Link>
                <button
                    type="button"
                    onClick={() => {
                        if (confirm(`Delete coupon "${coupon.code}"?`)) {
                            router.delete(`/admin/coupons/${coupon.id}`);
                        }
                    }}
                    className={dangerButtonClass}
                >
                    Delete coupon
                </button>
            </div>
            <CouponForm coupon={coupon} />
        </AdminLayout>
    );
}
