import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import CouponForm from '../../../components/admin/CouponForm';
import AdminLayout from '../../../layouts/AdminLayout';

export default function CreateCoupon() {
    return (
        <AdminLayout title="New coupon" active="promotions">
            <Head title="New coupon" />
            <div className="mb-5">
                <Link
                    href="/admin/promotions?tab=coupons"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to coupons
                    </span>
                </Link>
            </div>
            <CouponForm />
        </AdminLayout>
    );
}
