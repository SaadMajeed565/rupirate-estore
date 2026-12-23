import { Head, Link, router, useForm } from '@inertiajs/react';
import { formatDateShort } from '../../../lib/date';
import { useState } from 'react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';

type Member = {
    id: number;
    name?: string | null;
    email?: string | null;
    role: string;
    is_active: boolean;
};
type Company = {
    id: number;
    name: string;
    code: string;
    tax_id?: string | null;
    email?: string | null;
    phone?: string | null;
    billing_address?: string | null;
    shipping_address?: string | null;
    credit_limit_cents: number;
    credit_outstanding_cents: number;
    credit_available_cents: number;
    payment_terms_days: number;
    approval_threshold_cents?: number | null;
    customer_group_id?: number | null;
    is_active: boolean;
    members: Member[];
};
type Group = { id: number; name: string; code: string };
type CompanyOrder = {
    id: number;
    number: string;
    status: string;
    payment_status: string;
    total_cents: number;
    currency: string;
    payment_due_at?: string | null;
    purchase_order_number?: string | null;
    created_at?: string | null;
};
type Overdue = {
    id: number;
    number: string;
    company_name?: string | null;
    total_cents: number;
    currency: string;
    payment_due_at?: string | null;
    purchase_order_number?: string | null;
};

function CompanyFields({
    data,
    setData,
    groups,
}: {
    data: Record<string, any>;
    setData: (key: string, value: any) => void;
    groups: Group[];
}) {
    const text = (label: string, key: string, placeholder = '') => (
        <label className="text-xs text-[var(--color-muted)]">
            {label}
            <input
                value={data[key] ?? ''}
                onChange={(e) => setData(key, e.target.value)}
                placeholder={placeholder}
                className={inputClass}
            />
        </label>
    );
    return (
        <>
            {text('Company name', 'name')}
            {text('Tax ID', 'tax_id')}
            {text('Accounts email', 'email')}
            {text('Phone', 'phone')}
            <label className="text-xs text-[var(--color-muted)]">
                Credit limit
                <input
                    type="number"
                    min={0}
                    step="1"
                    value={data.credit_limit}
                    onChange={(e) => setData('credit_limit', e.target.value)}
                    className={inputClass}
                />
                <span className="mt-1 block">0 disables pay-later credit.</span>
            </label>
            <label className="text-xs text-[var(--color-muted)]">
                Payment terms (days)
                <input
                    type="number"
                    min={0}
                    max={365}
                    value={data.payment_terms_days}
                    onChange={(e) => setData('payment_terms_days', Number(e.target.value))}
                    className={inputClass}
                />
            </label>
            <label className="text-xs text-[var(--color-muted)]">
                Approval threshold
                <input
                    type="number"
                    min={0}
                    step="1"
                    value={data.approval_threshold}
                    onChange={(e) => setData('approval_threshold', e.target.value)}
                    placeholder="Blank = no approval"
                    className={inputClass}
                />
                <span className="mt-1 block">Buyer orders above this need an approver.</span>
            </label>
            <label className="text-xs text-[var(--color-muted)]">
                Customer group
                <select
                    value={data.customer_group_id ?? ''}
                    onChange={(e) => setData('customer_group_id', e.target.value ? Number(e.target.value) : null)}
                    className={selectClass}
                >
                    <option value="">Members' own groups</option>
                    {groups.map((group) => (
                        <option key={group.id} value={group.id}>
                            {group.name}
                        </option>
                    ))}
                </select>
            </label>
            {text('Billing address', 'billing_address')}
            {text('Shipping address', 'shipping_address')}
            <label className="flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={data.is_active}
                    onChange={(e) => setData('is_active', e.target.checked)}
                    className="h-4 w-4 accent-[var(--color-moss)]"
                />
                Active
            </label>
        </>
    );
}

function payload(data: Record<string, any>) {
    return {
        name: data.name,
        tax_id: data.tax_id || null,
        email: data.email || null,
        phone: data.phone || null,
        billing_address: data.billing_address || null,
        shipping_address: data.shipping_address || null,
        credit_limit_cents: Math.round(Number(data.credit_limit || 0) * 100),
        payment_terms_days: data.payment_terms_days,
        approval_threshold_cents: data.approval_threshold ? Math.round(Number(data.approval_threshold) * 100) : null,
        customer_group_id: data.customer_group_id,
        is_active: data.is_active,
    };
}

function CompanyCard({ company, groups }: { company: Company; groups: Group[] }) {
    const form = useForm({
        name: company.name,
        tax_id: company.tax_id ?? '',
        email: company.email ?? '',
        phone: company.phone ?? '',
        billing_address: company.billing_address ?? '',
        shipping_address: company.shipping_address ?? '',
        credit_limit: String(company.credit_limit_cents / 100),
        payment_terms_days: company.payment_terms_days,
        approval_threshold: company.approval_threshold_cents ? String(company.approval_threshold_cents / 100) : '',
        customer_group_id: company.customer_group_id ?? null,
        is_active: company.is_active,
    });
    const [memberEmail, setMemberEmail] = useState('');
    const [memberRole, setMemberRole] = useState('buyer');

    return (
        <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
            <div className="flex flex-wrap items-baseline justify-between gap-3">
                <h3 className="font-serif text-2xl tracking-tight">{company.name}</h3>
                <p className="text-sm text-[var(--color-muted)]">
                    {company.code} · outstanding {formatMoney(company.credit_outstanding_cents)} · available{' '}
                    {formatMoney(company.credit_available_cents)}
                </p>
            </div>
            <form
                className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
                onSubmit={(e) => {
                    e.preventDefault();
                    router.post(`/admin/extensions/companies/${company.id}`, payload(form.data), {
                        preserveScroll: true,
                    });
                }}
            >
                <CompanyFields data={form.data} setData={form.setData as any} groups={groups} />
                <button type="submit" className={`${primaryButtonClass} sm:col-span-2 lg:col-span-3`}>
                    Save company
                </button>
            </form>
            <div className="mt-5 border-t border-[var(--color-line)] pt-4">
                <p className="text-sm font-medium">Members</p>
                <ul className="mt-2 space-y-2">
                    {company.members.map((member) => (
                        <li key={member.id} className="flex flex-wrap items-center justify-between gap-2 text-sm">
                            <span>
                                {member.name ?? member.email}{' '}
                                <span className="text-[var(--color-muted)]">
                                    {member.email} · {member.role}
                                    {!member.is_active ? ' · deactivated' : ''}
                                </span>
                            </span>
                            <span className="flex items-center gap-2">
                                <select
                                    value={member.role}
                                    onChange={(e) =>
                                        router.post(
                                            `/admin/extensions/company-members/${member.id}`,
                                            {
                                                action: 'role',
                                                role: e.target.value,
                                            },
                                            { preserveScroll: true },
                                        )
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
                                        router.post(
                                            `/admin/extensions/company-members/${member.id}`,
                                            {
                                                action: 'toggle',
                                            },
                                            { preserveScroll: true },
                                        )
                                    }
                                    className="text-[var(--color-muted)] underline underline-offset-4"
                                >
                                    {member.is_active ? 'Deactivate' : 'Reactivate'}
                                </button>
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(
                                            `/admin/extensions/company-members/${member.id}`,
                                            {
                                                action: 'remove',
                                            },
                                            { preserveScroll: true },
                                        )
                                    }
                                    className="text-[var(--color-clay)] underline underline-offset-4"
                                >
                                    Remove
                                </button>
                            </span>
                        </li>
                    ))}
                    {company.members.length === 0 && (
                        <li className="text-sm text-[var(--color-muted)]">No members yet.</li>
                    )}
                </ul>
                <div className="mt-3 flex flex-wrap gap-2">
                    <input
                        type="email"
                        value={memberEmail}
                        onChange={(e) => setMemberEmail(e.target.value)}
                        placeholder="Member email (existing account)"
                        className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] px-3 py-2 text-sm"
                    />
                    <select
                        value={memberRole}
                        onChange={(e) => setMemberRole(e.target.value)}
                        className="rounded-[2px] border border-[var(--color-line)] px-3 py-2 text-sm"
                    >
                        <option value="buyer">Buyer</option>
                        <option value="approver">Approver</option>
                        <option value="admin">Admin</option>
                    </select>
                    <button
                        type="button"
                        onClick={() =>
                            router.post(
                                `/admin/extensions/companies/${company.id}/members`,
                                {
                                    email: memberEmail,
                                    role: memberRole,
                                },
                                { preserveScroll: true },
                            )
                        }
                        className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm hover:border-[var(--color-ink)]"
                    >
                        Add member
                    </button>
                </div>
            </div>
        </div>
    );
}

export default function AdminCompanies({
    companies,
    groups,
    overdueOrders,
    selectedCompanyId,
    companyOrders,
}: {
    companies: Company[];
    groups: Group[];
    overdueOrders: Overdue[];
    selectedCompanyId?: number | null;
    companyOrders: CompanyOrder[];
}) {
    const selected = companies.find((company) => company.id === selectedCompanyId) ?? null;
    const form = useForm({
        name: '',
        tax_id: '',
        email: '',
        phone: '',
        billing_address: '',
        shipping_address: '',
        credit_limit: '0',
        payment_terms_days: 30,
        approval_threshold: '',
        customer_group_id: null as number | null,
        is_active: true,
    });

    return (
        <AdminLayout title={selected ? selected.name : 'Companies'} active="companies">
            <Head title={selected ? `Admin Company ${selected.name}` : 'Admin Companies'} />
            {selected ? (
                <>
                    <Link
                        href="/admin/companies"
                        className="mb-6 inline-block text-sm text-[var(--color-moss)] underline underline-offset-4"
                    >
                        ← All companies
                    </Link>
                    <CompanyCard company={selected} groups={groups} />
                    <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Orders</h2>
                        <ul className="mt-3 grid gap-2 text-sm">
                            {companyOrders.map((order) => (
                                <li
                                    key={order.id}
                                    className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--color-line)] py-3 first:border-t-0"
                                >
                                    <span>
                                        <Link
                                            href={`/admin/orders/${order.id}`}
                                            className="font-medium underline underline-offset-4"
                                        >
                                            {order.number}
                                        </Link>{' '}
                                        <span className="text-[var(--color-muted)]">
                                            {order.status} · {order.payment_status}
                                            {order.purchase_order_number ? ` · PO ${order.purchase_order_number}` : ''}
                                            {order.payment_due_at
                                                ? ` · due ${formatDateShort(order.payment_due_at)}`
                                                : ''}
                                        </span>
                                    </span>
                                    <span>{formatMoney(order.total_cents, order.currency)}</span>
                                </li>
                            ))}
                            {companyOrders.length === 0 && (
                                <li className="text-[var(--color-muted)]">No orders for this company yet.</li>
                            )}
                        </ul>
                    </div>
                </>
            ) : (
                <>
                    {overdueOrders.length > 0 && (
                        <div className="mb-6 rounded-[2px] border border-danger-line bg-danger-soft">
                            <div className="px-6 pt-5">
                                <h2 className="font-serif text-2xl tracking-tight">Overdue credit orders</h2>
                            </div>
                            <DataGrid
                                id="admin-extensions-overdue-orders"
                                rows={overdueOrders}
                                rowId={(order) => order.id}
                                pageSize={15}
                                searchText={(o) =>
                                    `${o.number} ${o.company_name ?? ''} ${o.purchase_order_number ?? ''}`
                                }
                                searchPlaceholder="Search overdue orders..."
                                emptyTitle="No overdue orders"
                                massActions={[
                                    {
                                        value: 'export',
                                        label: 'Export selected CSV',
                                        run: (ids) =>
                                            exportSelectionCsv(
                                                'overdue-orders.csv',
                                                overdueOrders.filter((o) => ids.includes(o.id)),
                                                [
                                                    { label: 'Order', value: (o) => o.number },
                                                    { label: 'Company', value: (o) => o.company_name ?? '' },
                                                    { label: 'Total', value: (o) => (o.total_cents / 100).toFixed(2) },
                                                    { label: 'Currency', value: (o) => o.currency },
                                                    { label: 'PO number', value: (o) => o.purchase_order_number ?? '' },
                                                    { label: 'Due', value: (o) => o.payment_due_at ?? '' },
                                                ],
                                            ),
                                    },
                                ]}
                                columns={[
                                    {
                                        key: 'order',
                                        label: 'Order',
                                        sortValue: (o) => o.number,
                                        render: (o) => (
                                            <a
                                                href={`/admin/orders/${o.id}`}
                                                className="font-medium underline underline-offset-4"
                                            >
                                                {o.number}
                                            </a>
                                        ),
                                    },
                                    {
                                        key: 'company',
                                        label: 'Company',
                                        sortValue: (o) => o.company_name ?? '',
                                        render: (o) => o.company_name ?? '—',
                                    },
                                    {
                                        key: 'total',
                                        label: 'Total',
                                        sortValue: (o) => o.total_cents,
                                        render: (o) => formatMoney(o.total_cents, o.currency),
                                    },
                                    {
                                        key: 'po',
                                        label: 'PO number',
                                        hideOnMobile: true,
                                        sortValue: (o) => o.purchase_order_number ?? '',
                                        render: (o) => (
                                            <span className="text-[var(--color-muted)]">
                                                {o.purchase_order_number ?? '—'}
                                            </span>
                                        ),
                                    },
                                    {
                                        key: 'due',
                                        label: 'Due',
                                        hideOnMobile: true,
                                        sortValue: (o) => o.payment_due_at ?? '',
                                        render: (o) => (
                                            <span className="text-[var(--color-muted)]">
                                                {formatDateShort(o.payment_due_at)}
                                            </span>
                                        ),
                                    },
                                ]}
                            />
                        </div>
                    )}

                    <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">All companies</h2>
                        <ul className="mt-3 grid gap-2 text-sm">
                            {companies.map((company) => (
                                <li
                                    key={company.id}
                                    className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--color-line)] py-3 first:border-t-0"
                                >
                                    <span>
                                        <Link
                                            href={`/admin/companies/${company.id}`}
                                            className="font-medium underline underline-offset-4"
                                        >
                                            {company.name}
                                        </Link>{' '}
                                        <span className="inline-flex items-center gap-1.5 text-[var(--color-muted)]">
                                            <span
                                                className={`h-1.5 w-1.5 rounded-full ${company.is_active ? 'bg-[var(--color-moss)]' : 'bg-[var(--color-clay)]'}`}
                                            />
                                            {company.is_active ? 'Active' : 'Inactive'} · {company.code} ·{' '}
                                            {company.members.length} member{company.members.length === 1 ? '' : 's'}
                                        </span>
                                        <span className="block text-[var(--color-muted)]">
                                            Outstanding {formatMoney(company.credit_outstanding_cents)} · available{' '}
                                            {formatMoney(company.credit_available_cents)} of{' '}
                                            {formatMoney(company.credit_limit_cents)} credit
                                        </span>
                                    </span>
                                    <Link
                                        href={`/admin/companies/${company.id}`}
                                        className="text-sm text-[var(--color-moss)] underline underline-offset-4"
                                    >
                                        View
                                    </Link>
                                </li>
                            ))}
                            {companies.length === 0 && (
                                <li className="text-[var(--color-muted)]">
                                    No companies yet. Customers can also create one from their account.
                                </li>
                            )}
                        </ul>
                    </div>
                    <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">New company</h2>
                        <form
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
                            onSubmit={(e) => {
                                e.preventDefault();
                                router.post('/admin/extensions/companies', payload(form.data), {
                                    preserveScroll: true,
                                });
                            }}
                        >
                            <CompanyFields data={form.data} setData={form.setData as any} groups={groups} />
                            <button type="submit" className={`${primaryButtonClass} sm:col-span-2 lg:col-span-3`}>
                                Create company
                            </button>
                        </form>
                    </div>
                </>
            )}
        </AdminLayout>
    );
}
