import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import AccountLayout from '../../layouts/AccountLayout';
import type { Address } from '../../types';

type Props = {
    account: { name: string; email: string; role: string };
    addresses: Address[];
};

const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm focus:border-[var(--color-moss)]';

export default function Addresses({ addresses }: Props) {
    const [editing, setEditing] = useState<Address | null>(null);
    const form = useForm({
        label: '',
        name: '',
        phone: '',
        line1: '',
        line2: '',
        city: '',
        state: '',
        postal_code: '',
        country: '',
        is_default_shipping: false,
        is_default_billing: false,
    });

    function startEdit(address: Address) {
        setEditing(address);
        form.setData({
            label: address.label ?? '',
            name: address.name,
            phone: address.phone ?? '',
            line1: address.line1,
            line2: address.line2 ?? '',
            city: address.city,
            state: address.state ?? '',
            postal_code: address.postal_code,
            country: address.country,
            is_default_shipping: address.is_default_shipping,
            is_default_billing: address.is_default_billing,
        });
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (editing) {
            form.post(`/account/addresses/${editing.id}`, { onSuccess: () => setEditing(null) });
        } else {
            form.post('/account/addresses', { onSuccess: () => form.reset() });
        }
    }

    const fields: { key: keyof typeof form.data; label: string; required?: boolean }[] = [
        { key: 'label', label: 'Label (Home, Office…)' },
        { key: 'name', label: 'Full name', required: true },
        { key: 'phone', label: 'Phone' },
        { key: 'line1', label: 'Address line 1', required: true },
        { key: 'line2', label: 'Address line 2' },
        { key: 'city', label: 'City', required: true },
        { key: 'state', label: 'State / region' },
        { key: 'postal_code', label: 'Postal code' },
        { key: 'country', label: 'Country', required: true },
    ];

    return (
        <AccountLayout title="Address book" active="addresses">
            <Head title="Address book" />
            <div className="grid gap-6 lg:grid-cols-2">
                <div className="space-y-4">
                    {addresses.length === 0 && (
                        <p className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-6 py-10 text-center text-sm text-[var(--color-muted)]">
                            No saved addresses yet. Add one to check out faster.
                        </p>
                    )}
                    {addresses.map((address) => (
                        <div
                            key={address.id}
                            className="rounded-[2px] border border-[var(--color-line)] bg-surface p-5"
                        >
                            <div className="flex items-start justify-between gap-3">
                                <p className="font-medium">
                                    {address.label || address.name}
                                    {address.is_default_shipping && (
                                        <span className="ml-2 rounded-full bg-success-soft px-2 py-0.5 text-[10px] font-medium tracking-wide text-success uppercase">
                                            Default shipping
                                        </span>
                                    )}
                                    {address.is_default_billing && (
                                        <span className="ml-2 rounded-full bg-sand px-2 py-0.5 text-[10px] font-medium tracking-wide text-[var(--color-muted)] uppercase">
                                            Default billing
                                        </span>
                                    )}
                                </p>
                            </div>
                            <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                                {address.name}
                                <br />
                                {address.line1}
                                {address.line2 ? `, ${address.line2}` : ''}
                                <br />
                                {address.city}
                                {address.state ? `, ${address.state}` : ''} {address.postal_code}
                                <br />
                                {address.country}
                                {address.phone ? ` · ${address.phone}` : ''}
                            </p>
                            <div className="mt-4 flex flex-wrap gap-2 text-sm">
                                <button
                                    type="button"
                                    onClick={() => startEdit(address)}
                                    className="rounded-[2px] border border-[var(--color-line)] px-3 py-1.5"
                                >
                                    Edit
                                </button>
                                {!address.is_default_shipping && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(
                                                `/account/addresses/${address.id}/default`,
                                                { kind: 'shipping' },
                                                { preserveScroll: true },
                                            )
                                        }
                                        className="rounded-[2px] border border-[var(--color-line)] px-3 py-1.5"
                                    >
                                        Make default shipping
                                    </button>
                                )}
                                {!address.is_default_billing && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(
                                                `/account/addresses/${address.id}/default`,
                                                { kind: 'billing' },
                                                { preserveScroll: true },
                                            )
                                        }
                                        className="rounded-[2px] border border-[var(--color-line)] px-3 py-1.5"
                                    >
                                        Make default billing
                                    </button>
                                )}
                                <button
                                    type="button"
                                    onClick={() =>
                                        confirm('Delete this address?') &&
                                        router.delete(`/account/addresses/${address.id}`, { preserveScroll: true })
                                    }
                                    className="rounded-[2px] border border-danger-line px-3 py-1.5 text-danger"
                                >
                                    Delete
                                </button>
                            </div>
                        </div>
                    ))}
                </div>

                <form
                    onSubmit={submit}
                    className="h-fit rounded-[2px] border border-[var(--color-line)] bg-surface p-6"
                >
                    <h2 className="font-serif text-2xl tracking-tight">
                        {editing ? 'Edit address' : 'Add an address'}
                    </h2>
                    <div className="mt-5 grid gap-4 sm:grid-cols-2">
                        {fields.map((field) => (
                            <label key={field.key} className="block text-sm">
                                <span className="mb-1.5 block text-[var(--color-muted)]">{field.label}</span>
                                <input
                                    required={field.required}
                                    value={String(form.data[field.key] ?? '')}
                                    onChange={(e) => form.setData(field.key, e.target.value as never)}
                                    className={inputClass}
                                />
                                {form.errors[field.key] && (
                                    <p className="mt-1 text-xs text-danger">{form.errors[field.key]}</p>
                                )}
                            </label>
                        ))}
                    </div>
                    <div className="mt-4 flex flex-wrap gap-5 text-sm">
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.is_default_shipping}
                                onChange={(e) => form.setData('is_default_shipping', e.target.checked)}
                            />
                            Default shipping
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.is_default_billing}
                                onChange={(e) => form.setData('is_default_billing', e.target.checked)}
                            />
                            Default billing
                        </label>
                    </div>
                    <div className="mt-6 flex gap-2">
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-[2px] bg-[var(--color-ink)] px-5 py-2.5 text-sm text-white disabled:opacity-60"
                        >
                            {editing ? 'Save address' : 'Add address'}
                        </button>
                        {editing && (
                            <button
                                type="button"
                                onClick={() => {
                                    setEditing(null);
                                    form.reset();
                                }}
                                className="rounded-[2px] border border-[var(--color-line)] px-5 py-2.5 text-sm"
                            >
                                Cancel
                            </button>
                        )}
                    </div>
                </form>
            </div>
        </AccountLayout>
    );
}
