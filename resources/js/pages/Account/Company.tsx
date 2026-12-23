import { router, useForm } from '@inertiajs/react';
import { formatDateShort } from '../../lib/date';
import { useState } from 'react';
import { formatMoney } from '../../lib/money';

type Company = {
    id: number;
    name: string;
    code: string;
    tax_id?: string | null;
    email?: string | null;
    credit_limit_cents: number;
    credit_outstanding_cents: number;
    credit_available_cents: number;
    payment_terms_days: number;
    approval_threshold_cents?: number | null;
    your_role: string;
};
type Member = {
    id: number;
    user_id: number;
    name?: string | null;
    email?: string | null;
    role: string;
    is_active: boolean;
    is_you: boolean;
};
type CompanyOrder = {
    id: number;
    number: string;
    customer_name: string;
    status: string;
    payment_status: string;
    approval_status: string;
    total_cents: number;
    currency: string;
    purchase_order_number?: string | null;
    payment_method_code?: string | null;
    payment_due_at?: string | null;
    overdue: boolean;
    placed_by_you: boolean;
};
export type CompanyData = {
    company: Company | null;
    members: Member[];
    pending_approvals: CompanyOrder[];
    credit_orders: CompanyOrder[];
    orders?: CompanyOrder[];
};

const inputClass = 'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm';
const cardClass = 'rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5';

function OrderRow({ order, canApprove }: { order: CompanyOrder; canApprove?: boolean }) {
    return (
        <li className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3.5 text-sm first:border-t-0">
            <span>
                <span className="font-medium text-[var(--color-ink)]">{order.number}</span>
                <span className="text-[var(--color-muted)]">
                    {' '}
                    · {order.customer_name} · {order.status.replaceAll('_', ' ')} · {order.payment_status}
                    {order.purchase_order_number ? ` · PO ${order.purchase_order_number}` : ''}
                    {order.payment_due_at ? ` · due ${formatDateShort(order.payment_due_at)}` : ''}
                </span>
                {order.overdue && (
                    <span className="ml-2 rounded-full bg-danger-soft px-2 py-0.5 text-xs font-medium text-danger">
                        Overdue
                    </span>
                )}
            </span>
            <span className="flex items-center gap-3">
                <span>{formatMoney(order.total_cents, order.currency)}</span>
                {canApprove && !order.placed_by_you && (
                    <>
                        <button
                            type="button"
                            onClick={() =>
                                router.post(`/account/company/orders/${order.id}/approval`, { action: 'approve' })
                            }
                            className="rounded-full bg-[var(--color-moss)] px-4 py-1.5 text-sm font-medium text-white"
                        >
                            Approve
                        </button>
                        <button
                            type="button"
                            onClick={() =>
                                router.post(`/account/company/orders/${order.id}/approval`, { action: 'reject' })
                            }
                            className="text-[var(--color-clay)] underline underline-offset-4"
                        >
                            Reject
                        </button>
                    </>
                )}
                {canApprove && order.placed_by_you && (
                    <span className="text-xs text-[var(--color-muted)]">Awaiting another approver</span>
                )}
            </span>
        </li>
    );
}

export function CompanyCreateSection() {
    const createForm = useForm({
        name: '',
        tax_id: '',
        email: '',
        phone: '',
        billing_address: '',
        shipping_address: '',
    });
    return (
        <div className={cardClass}>
            <h2 className="font-serif text-2xl tracking-tight">Create a company account</h2>
            <p className="mt-2 max-w-2xl text-sm leading-7 text-[var(--color-muted)]">
                Company accounts get team members with buyer/approver roles, purchase-order numbers at checkout, quote
                requests, and — once the store team sets a limit — pay-later credit terms.
            </p>
            <form
                className="mt-5 grid max-w-2xl gap-3 sm:grid-cols-2"
                onSubmit={(e) => {
                    e.preventDefault();
                    createForm.post('/account/company');
                }}
            >
                <input
                    value={createForm.data.name}
                    onChange={(e) => createForm.setData('name', e.target.value)}
                    placeholder="Company name"
                    className={`${inputClass} sm:col-span-2`}
                    required
                />
                <input
                    value={createForm.data.tax_id}
                    onChange={(e) => createForm.setData('tax_id', e.target.value)}
                    placeholder="Tax ID (optional)"
                    className={inputClass}
                />
                <input
                    type="email"
                    value={createForm.data.email}
                    onChange={(e) => createForm.setData('email', e.target.value)}
                    placeholder="Accounts email (optional)"
                    className={inputClass}
                />
                <input
                    value={createForm.data.phone}
                    onChange={(e) => createForm.setData('phone', e.target.value)}
                    placeholder="Phone (optional)"
                    className={inputClass}
                />
                <input
                    value={createForm.data.billing_address}
                    onChange={(e) => createForm.setData('billing_address', e.target.value)}
                    placeholder="Billing address (optional)"
                    className={inputClass}
                />
                <input
                    value={createForm.data.shipping_address}
                    onChange={(e) => createForm.setData('shipping_address', e.target.value)}
                    placeholder="Shipping address (optional)"
                    className={`${inputClass} sm:col-span-2`}
                />
                <button
                    type="submit"
                    disabled={createForm.processing}
                    className="rounded-full bg-[var(--color-moss)] px-6 py-2.5 text-sm font-medium text-white disabled:opacity-60 sm:col-span-2"
                >
                    Create company account
                </button>
            </form>
        </div>
    );
}

export function CompanyTeamSection({ data }: { data: CompanyData }) {
    const [memberEmail, setMemberEmail] = useState('');
    const [memberRole, setMemberRole] = useState('buyer');
    const company = data.company;
    if (!company) return <CompanyCreateSection />;
    const isAdmin = company.your_role === 'admin';
    const canApprove = company.your_role === 'approver' || isAdmin;
    return (
        <>
            <h2 className="font-serif text-3xl tracking-tight">{company.name}</h2>
            <div className="mt-6 grid gap-6 sm:grid-cols-2">
                <div className={cardClass}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Your role</p>
                    <p className="mt-2 font-serif text-3xl tracking-tight capitalize">{company.your_role}</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        {company.code}
                        {company.tax_id ? ` · Tax ID ${company.tax_id}` : ''}
                    </p>
                </div>
                <div className={cardClass}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Approvals</p>
                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                        {company.approval_threshold_cents
                            ? `Buyer orders over ${formatMoney(company.approval_threshold_cents)} need an approver.`
                            : 'No approval threshold set.'}
                    </p>
                </div>
            </div>

            {data.pending_approvals.length > 0 && (
                <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Pending approvals</h2>
                    </div>
                    <ul>
                        {data.pending_approvals.map((order) => (
                            <OrderRow key={order.id} order={order} canApprove={canApprove} />
                        ))}
                    </ul>
                </div>
            )}

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Team members</h2>
                </div>
                <ul>
                    {data.members.map((member) => (
                        <li
                            key={member.id}
                            className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3.5 text-sm first:border-t-0"
                        >
                            <span>
                                <span className="font-medium text-[var(--color-ink)]">
                                    {member.name ?? member.email}
                                </span>
                                <span className="text-[var(--color-muted)]">
                                    {' '}
                                    · {member.email} · {member.role}
                                    {member.is_you ? ' · you' : ''}
                                    {!member.is_active ? ' · deactivated' : ''}
                                </span>
                            </span>
                            {isAdmin && !member.is_you && (
                                <span className="flex items-center gap-2">
                                    <select
                                        value={member.role}
                                        onChange={(e) =>
                                            router.post(`/account/company/members/${member.id}`, {
                                                action: 'role',
                                                role: e.target.value,
                                            })
                                        }
                                        className="rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-sm"
                                    >
                                        <option value="buyer">Buyer</option>
                                        <option value="approver">Approver</option>
                                        <option value="admin">Admin</option>
                                    </select>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(`/account/company/members/${member.id}`, { action: 'toggle' })
                                        }
                                        className="text-[var(--color-muted)] underline underline-offset-4"
                                    >
                                        {member.is_active ? 'Deactivate' : 'Reactivate'}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(`/account/company/members/${member.id}`, { action: 'remove' })
                                        }
                                        className="text-[var(--color-clay)] underline underline-offset-4"
                                    >
                                        Remove
                                    </button>
                                </span>
                            )}
                        </li>
                    ))}
                </ul>
                {isAdmin && (
                    <div className="flex flex-wrap gap-2 border-t border-[var(--color-line)] px-6 py-4">
                        <input
                            type="email"
                            value={memberEmail}
                            onChange={(e) => setMemberEmail(e.target.value)}
                            placeholder="Teammate email (must already have an account)"
                            className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm"
                        />
                        <select
                            value={memberRole}
                            onChange={(e) => setMemberRole(e.target.value)}
                            className="rounded-[2px] border border-[var(--color-line)] px-3 py-2.5 text-sm"
                        >
                            <option value="buyer">Buyer</option>
                            <option value="approver">Approver</option>
                            <option value="admin">Admin</option>
                        </select>
                        <button
                            type="button"
                            onClick={() =>
                                router.post('/account/company/members', { email: memberEmail, role: memberRole })
                            }
                            className="rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                        >
                            Add member
                        </button>
                    </div>
                )}
            </div>
        </>
    );
}

export function CompanyCreditSection({ data }: { data: CompanyData }) {
    const company = data.company;
    if (!company) return null;
    return (
        <>
            <div className="grid gap-6 sm:grid-cols-2">
                <div className={cardClass}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Credit</p>
                    {company.credit_limit_cents > 0 ? (
                        <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                            Limit {formatMoney(company.credit_limit_cents)}
                            <br />
                            Outstanding {formatMoney(company.credit_outstanding_cents)}
                            <br />
                            <span className="font-medium text-[var(--color-ink)]">
                                Available {formatMoney(company.credit_available_cents)}
                            </span>{' '}
                            · Net {company.payment_terms_days} days
                        </p>
                    ) : (
                        <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                            No credit limit yet — the store team sets it in admin.
                        </p>
                    )}
                </div>
                <div className={cardClass}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Terms</p>
                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                        {company.credit_limit_cents > 0
                            ? `Pay-later orders are due Net ${company.payment_terms_days} days from the order date.`
                            : 'Credit terms appear here once the store team sets a limit.'}
                    </p>
                </div>
            </div>

            {data.credit_orders.length > 0 && (
                <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Credit orders</h2>
                    </div>
                    <ul>
                        {data.credit_orders.map((order) => (
                            <OrderRow key={order.id} order={order} />
                        ))}
                    </ul>
                </div>
            )}
            {data.credit_orders.length === 0 && (
                <p className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-8 text-sm text-[var(--color-muted)]">
                    No credit orders yet.
                </p>
            )}
        </>
    );
}
