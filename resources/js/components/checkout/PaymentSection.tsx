import type { CheckoutPaymentMethod } from '../../types';
import {
    cardClass,
    errorClass,
    inputClass,
    SectionHeader,
    type CheckoutErrors,
    type CheckoutForm,
    type CompanyInfo,
    type MoneyFn,
    type SectionState,
} from './CheckoutShared';

export function PaymentSection({
    form,
    errors,
    state,
    company,
    money,
    paymentMethods,
}: {
    form: CheckoutForm;
    errors: CheckoutErrors;
    state: SectionState;
    company: CompanyInfo | null;
    money: MoneyFn;
    paymentMethods: CheckoutPaymentMethod[];
}) {
    return (
        <section id="checkout-payment" className={cardClass} aria-label="Payment">
            <SectionHeader step={3} title="Payment" state={state} hint="Choose how you want to pay." />
            {company && (
                <div className="mt-5 rounded-[2px] border border-[var(--color-line)] bg-paper p-4">
                    <h3 className="font-serif text-lg">Company order</h3>
                    <p className="mt-1 text-sm leading-7 text-[var(--color-muted)]">
                        Ordering for {company.name} as {company.role}.
                        {company.credit_limit_cents > 0
                            ? ` Credit available ${money(company.credit_available_cents)} on net ${company.payment_terms_days} day terms.`
                            : ''}
                        {company.approval_threshold_cents && company.role === 'buyer'
                            ? ` Orders over ${money(company.approval_threshold_cents)} need an approver before processing.`
                            : ''}
                    </p>
                    <label className="mt-3 block text-sm">
                        <span className="mb-2 block text-[var(--color-muted)]">Purchase order number (optional)</span>
                        <input
                            id="checkout-purchase-order-number"
                            aria-invalid={Boolean(errors.purchase_order_number)}
                            value={form.data.purchase_order_number}
                            onChange={(e) => form.setData('purchase_order_number', e.target.value)}
                            className={inputClass}
                            placeholder="PO-12345"
                        />
                        {errors.purchase_order_number && <p className={errorClass}>{errors.purchase_order_number}</p>}
                    </label>
                </div>
            )}
            <div className="mt-5 space-y-3" role="radiogroup" aria-label="Payment methods">
                {paymentMethods.map((method) => {
                    const selected = form.data.payment_method === method.code;
                    return (
                        <label
                            key={method.code}
                            className={`flex cursor-pointer items-start gap-3 rounded-[2px] border p-4 text-sm transition ${
                                selected
                                    ? 'border-[var(--color-moss)] bg-success-soft'
                                    : 'border-[var(--color-line)] hover:border-[var(--color-moss)]/60'
                            }`}
                        >
                            <input
                                type="radio"
                                name="payment_method"
                                checked={selected}
                                onChange={() => form.setData('payment_method', method.code)}
                                className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                            />
                            <span>
                                <span className="flex flex-wrap items-center gap-2 font-medium text-[var(--color-ink)]">
                                    {method.title}
                                    {selected && (
                                        <span className="inline-flex items-center gap-1.5 text-xs font-medium text-[var(--color-moss)]">
                                            <span
                                                className="h-2 w-2 rounded-full bg-[var(--color-moss)]"
                                                aria-hidden="true"
                                            />
                                            Selected
                                        </span>
                                    )}
                                </span>
                                {method.description && (
                                    <span className="mt-1 block text-[var(--color-muted)]">{method.description}</span>
                                )}
                                {selected && method.instructions && (
                                    <span className="mt-2 block whitespace-pre-line text-[var(--color-muted)]">
                                        {method.instructions}
                                    </span>
                                )}
                            </span>
                        </label>
                    );
                })}
                {paymentMethods.length === 0 && (
                    <p className="flex items-center gap-2 text-sm text-danger-dark">
                        <span className="h-2 w-2 rounded-full bg-danger" aria-hidden="true" />
                        No payment methods are currently available. Please contact support.
                    </p>
                )}
                {errors.payment_method && <p className={errorClass}>{errors.payment_method}</p>}
            </div>
        </section>
    );
}
