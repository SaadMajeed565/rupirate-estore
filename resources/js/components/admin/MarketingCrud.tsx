import { Head, Link, router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import type { ReactNode } from 'react';
import AdminLayout from '../../layouts/AdminLayout';
import type { MarketingLookups, Paginator } from '../../types';
import Pagination from '../Pagination';
import FormSection, {
    FormField,
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from './FormField';
import StatusBadge from './StatusBadge';

export type MarketingField = {
    name: string;
    label: string;
    type?: 'text' | 'textarea' | 'number' | 'checkbox' | 'select' | 'datetime';
    required?: boolean;
    hint?: string;
    options?: { value: string; label: string }[];
    lookup?: keyof MarketingLookups;
    lookupValue?: 'id' | 'code';
    optionalNumber?: boolean;
    defaultValue?: string | number | boolean | null;
    wide?: boolean;
};

export type MarketingColumn = {
    label: string;
    render: (row: any) => ReactNode;
};

export type MarketingResource = {
    title: string;
    singular: string;
    active: string;
    basePath: string;
    description?: string;
    fields: MarketingField[];
    columns: MarketingColumn[];
    rowLabel: (row: any) => string;
    extraActions?: (row: any) => ReactNode;
};

function fieldOptions(field: MarketingField, lookups?: MarketingLookups) {
    if (field.options) return field.options;
    if (field.lookup && lookups) {
        return (lookups[field.lookup] as any[]).map((item) => ({
            value: String(field.lookupValue === 'code' ? item.code : item.id),
            label: item.name,
        }));
    }
    return [];
}

function initialValue(field: MarketingField, record?: any) {
    const value = record?.[field.name];
    if (value !== undefined && value !== null) {
        if (field.type === 'datetime') return String(value).slice(0, 16);
        return value;
    }
    if (field.defaultValue !== undefined) return field.defaultValue;
    if (field.type === 'checkbox') return false;
    if (field.type === 'number') return field.optionalNumber ? null : 0;
    if (field.lookup) return null;
    return '';
}

export function MarketingIndex({
    resource,
    paginator,
    intro,
    children,
}: {
    resource: MarketingResource;
    paginator: Paginator<any>;
    intro?: ReactNode;
    children?: ReactNode;
}) {
    return (
        <AdminLayout
            title={resource.title}
            active={resource.active}
            actions={
                <Link href={`${resource.basePath}/create`} className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New {resource.singular}
                    </span>
                </Link>
            }
        >
            <Head title={`Admin ${resource.title}`} />
            {intro}
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
                            <tr>
                                {resource.columns.map((column) => (
                                    <th key={column.label} className="px-6 py-3 font-medium">
                                        {column.label}
                                    </th>
                                ))}
                                <th className="px-6 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {paginator.data.length === 0 ? (
                                <tr>
                                    <td colSpan={resource.columns.length + 1} className="px-6 py-14 text-center">
                                        <p className="font-serif text-2xl tracking-tight">No {resource.title.toLowerCase()} yet</p>
                                        {resource.description && (
                                            <p className="mt-2 text-sm text-[var(--color-muted)]">{resource.description}</p>
                                        )}
                                        <Link href={`${resource.basePath}/create`} className={`${primaryButtonClass} mt-5`}>
                                            <span className="inline-flex items-center gap-1.5">
                                                <Plus size={15} strokeWidth={1.9} />
                                                New {resource.singular}
                                            </span>
                                        </Link>
                                    </td>
                                </tr>
                            ) : (
                                paginator.data.map((row) => (
                                    <tr key={row.id} className="border-t border-[var(--color-line)]">
                                        {resource.columns.map((column) => (
                                            <td key={column.label} className="px-6 py-4 text-[var(--color-ink)]">
                                                {column.render(row)}
                                            </td>
                                        ))}
                                        <td className="px-6 py-4">
                                            <div className="flex items-center justify-end gap-3 text-xs">
                                                {resource.extraActions?.(row)}
                                                <Link
                                                    href={`${resource.basePath}/${row.id}/edit`}
                                                    className="font-medium text-[var(--color-moss)] hover:underline"
                                                >
                                                    Edit
                                                </Link>
                                                <button
                                                    type="button"
                                                    onClick={() => {
                                                        if (confirm(`Delete "${resource.rowLabel(row)}"?`)) {
                                                            router.delete(`${resource.basePath}/${row.id}`, {
                                                                preserveScroll: true,
                                                            });
                                                        }
                                                    }}
                                                    className="text-[#b45443] hover:underline"
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
                <Pagination paginator={paginator} />
            </div>
            {children}
        </AdminLayout>
    );
}

export function MarketingForm({
    resource,
    record,
    lookups,
}: {
    resource: MarketingResource;
    record?: any;
    lookups?: MarketingLookups;
}) {
    const isEdit = Boolean(record);
    const initial: Record<string, any> = {};
    for (const field of resource.fields) initial[field.name] = initialValue(field, record);
    const form = useForm(initial);

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.transform((data) => {
            const next: Record<string, any> = { ...data };
            for (const field of resource.fields) {
                const value = next[field.name];
                if (field.type === 'datetime') {
                    next[field.name] = value ? new Date(value).toISOString() : null;
                } else if (field.lookup && field.lookupValue !== 'code') {
                    next[field.name] = value === '' || value === null ? null : Number(value);
                } else if (field.lookup && field.lookupValue === 'code') {
                    next[field.name] = value === '' ? null : value;
                } else if (field.type === 'number' && field.optionalNumber) {
                    next[field.name] = value === '' || value === null ? null : Number(value);
                } else if (field.type === 'number') {
                    next[field.name] = value === '' || value === null ? 0 : Number(value);
                } else if (field.name === 'status_code') {
                    next[field.name] = Number(value);
                }
            }
            return next;
        });
        if (isEdit) {
            form.post(`${resource.basePath}/${record.id}`);
        } else {
            form.post(resource.basePath);
        }
    }

    return (
        <AdminLayout title={`${isEdit ? 'Edit' : 'New'} ${resource.singular}`} active={resource.active}>
            <Head title={`Admin ${resource.title}`} />
            <form onSubmit={submit} className="space-y-6">
                <FormSection title={`${resource.singular[0].toUpperCase()}${resource.singular.slice(1)} details`} description={resource.description}>
                    <div className="grid gap-5 sm:grid-cols-2">
                        {resource.fields.map((field) => {
                            const value = form.data[field.name];
                            const error = (form.errors as Record<string, string>)[field.name];
                            if (field.type === 'checkbox') {
                                return (
                                    <label
                                        key={field.name}
                                        className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                                    >
                                        <input
                                            type="checkbox"
                                            className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                            checked={Boolean(value)}
                                            onChange={(e) => form.setData(field.name, e.target.checked)}
                                        />
                                        <span>
                                            <span className="block font-medium">{field.label}</span>
                                            {field.hint && (
                                                <span className="mt-0.5 block text-xs text-[var(--color-muted)]">{field.hint}</span>
                                            )}
                                        </span>
                                    </label>
                                );
                            }
                            return (
                                <FormField
                                    key={field.name}
                                    label={field.label}
                                    required={field.required}
                                    error={error}
                                    hint={field.hint}
                                    className={field.wide || field.type === 'textarea' ? 'sm:col-span-2' : ''}
                                >
                                    {field.type === 'textarea' ? (
                                        <textarea
                                            value={value ?? ''}
                                            onChange={(e) => form.setData(field.name, e.target.value)}
                                            className={`${inputClass} min-h-32`}
                                        />
                                    ) : field.type === 'select' || field.lookup ? (
                                        <select
                                            value={value ?? ''}
                                            onChange={(e) => form.setData(field.name, e.target.value)}
                                            className={selectClass}
                                        >
                                            {field.lookup && <option value="">Any / all</option>}
                                            {fieldOptions(field, lookups).map((option) => (
                                                <option key={option.value} value={option.value}>
                                                    {option.label}
                                                </option>
                                            ))}
                                        </select>
                                    ) : (
                                        <input
                                            type={field.type === 'number' ? 'number' : field.type === 'datetime' ? 'datetime-local' : 'text'}
                                            value={value ?? ''}
                                            onChange={(e) => form.setData(field.name, e.target.value)}
                                            className={inputClass}
                                        />
                                    )}
                                </FormField>
                            );
                        })}
                    </div>
                </FormSection>
                <div className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}>
                    <Link href={resource.basePath} className={secondaryButtonClass}>
                        Cancel
                    </Link>
                    <div className="flex flex-wrap items-center justify-end gap-3">
                        {form.hasErrors && <p className="text-xs text-[#b45443]">Please fix the highlighted fields.</p>}
                        <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                            {form.processing ? 'Saving...' : isEdit ? 'Save changes' : `Create ${resource.singular}`}
                        </button>
                    </div>
                </div>
            </form>
        </AdminLayout>
    );
}

export function ActiveBadge({ active }: { active: boolean }) {
    return <StatusBadge tone={active ? 'moss' : 'slate'}>{active ? 'Active' : 'Inactive'}</StatusBadge>;
}
