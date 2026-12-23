import { Head, Link, usePage } from '@inertiajs/react';
import { CheckCircle2, Clock3, XCircle } from 'lucide-react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { SharedProps } from '../../types';

type Props = {
    orderNumber: string;
    paymentStatus: string;
    status: string;
    orderTotalCents: number;
    currency?: string;
    paymentMethodTitle?: string | null;
    paymentInstructions?: string | null;
    shippingMethodTitle?: string | null;
};

export default function Thanks({
    orderNumber,
    paymentStatus,
    status,
    orderTotalCents,
    currency = 'USD',
    paymentMethodTitle = null,
    paymentInstructions = null,
    shippingMethodTitle = null,
}: Props) {
    const { auth } = usePage<{ auth: SharedProps['auth'] }>().props;
    const paid = paymentStatus === 'paid';
    const failed = paymentStatus === 'failed' || status === 'cancelled';

    return (
        <StoreLayout>
            <Head title="Order received" />
            <div className="mx-auto max-w-2xl px-4 py-20 text-center sm:px-6">
                <div className="mx-auto flex h-16 w-16 items-center justify-center rounded-full bg-stone-100 text-stone-900">
                    {failed ? (
                        <XCircle className="h-8 w-8" />
                    ) : paid ? (
                        <CheckCircle2 className="h-8 w-8" />
                    ) : (
                        <Clock3 className="h-8 w-8" />
                    )}
                </div>
                <p className="mt-6 text-sm font-medium uppercase tracking-[0.2em] text-stone-500">
                    {failed ? 'Payment not completed' : paid ? 'Order confirmed' : 'Order received'}
                </p>
                <h1 className="mt-3 text-4xl font-semibold tracking-tight text-stone-950">
                    {failed
                        ? 'This order was not paid.'
                        : paid
                          ? 'Thank you for your order.'
                          : "We're waiting for payment confirmation."}
                </h1>
                <p className="mt-4 text-stone-600">
                    {failed ? (
                        <>
                            Order <span className="font-medium text-stone-900">{orderNumber}</span> was not completed.
                            If you were charged, contact support with this order number.
                        </>
                    ) : paid ? (
                        <>
                            Your order <span className="font-medium text-stone-900">{orderNumber}</span> has been
                            confirmed. A confirmation email will be sent to the address you provided.
                        </>
                    ) : (
                        <>
                            Order <span className="font-medium text-stone-900">{orderNumber}</span> was created. If you
                            just paid, confirmation may take a moment to arrive.
                        </>
                    )}
                </p>
                <div className="mx-auto mt-8 max-w-sm rounded-2xl border border-stone-200 bg-stone-50 p-5 text-left">
                    <div className="flex items-center justify-between text-sm">
                        <span className="text-stone-500">Order</span>
                        <span className="font-medium text-stone-900">{orderNumber}</span>
                    </div>
                    <div className="mt-2 flex items-center justify-between text-sm">
                        <span className="text-stone-500">Payment</span>
                        <span className="font-medium capitalize text-stone-900">{paymentStatus}</span>
                    </div>
                    {paymentMethodTitle && (
                        <div className="mt-2 flex items-center justify-between text-sm">
                            <span className="text-stone-500">Payment method</span>
                            <span className="font-medium text-stone-900">{paymentMethodTitle}</span>
                        </div>
                    )}
                    {shippingMethodTitle && (
                        <div className="mt-2 flex items-center justify-between text-sm">
                            <span className="text-stone-500">Shipping</span>
                            <span className="font-medium text-stone-900">{shippingMethodTitle}</span>
                        </div>
                    )}
                    <div className="mt-2 flex items-center justify-between text-sm">
                        <span className="text-stone-500">Total</span>
                        <span className="font-medium text-stone-900">{formatMoney(orderTotalCents, currency)}</span>
                    </div>
                </div>
                {!paid && !failed && paymentInstructions && (
                    <div className="mx-auto mt-6 max-w-sm rounded-2xl border border-stone-200 bg-surface p-5 text-left text-sm text-stone-600">
                        <p className="font-medium text-stone-900">How to pay</p>
                        <p className="mt-2 whitespace-pre-line">{paymentInstructions}</p>
                    </div>
                )}
                <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
                    <Link
                        href="/products"
                        className="inline-flex rounded-md bg-stone-900 px-6 py-3 text-sm font-medium text-white hover:bg-stone-800"
                    >
                        Continue shopping
                    </Link>
                    {auth.user && (
                        <Link
                            href="/account/orders"
                            className="inline-flex rounded-md border border-stone-300 px-6 py-3 text-sm font-medium text-stone-800 hover:bg-stone-50"
                        >
                            View your orders
                        </Link>
                    )}
                </div>
            </div>
        </StoreLayout>
    );
}
