import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Entry = {
    id: number;
    log_name: string | null;
    description: string;
    event: string | null;
    subject_type: string | null;
    subject_id: number | null;
    causer_type: string | null;
    causer_id: number | null;
    properties: unknown;
    created_at: string;
};
type Filters = {
    q: string | null;
    event: string | null;
    log: string | null;
    subject_type: string | null;
    subject_id: number | null;
    causer_id: number | null;
};

export default function AuditIndex({
    entries,
    total,
    page,
    perPage,
    filters,
}: {
    entries: Entry[];
    total: number;
    page: number;
    perPage: number;
    filters: Filters;
}) {
    const [q, setQ] = useState(filters.q ?? '');
    const [event, setEvent] = useState(filters.event ?? '');
    const [log, setLog] = useState(filters.log ?? '');
    const [subjectType, setSubjectType] = useState(filters.subject_type ?? '');
    const [subjectId, setSubjectId] = useState(filters.subject_id ? String(filters.subject_id) : '');
    const [causerId, setCauserId] = useState(filters.causer_id ? String(filters.causer_id) : '');

    function params(nextPage: number) {
        const search = new URLSearchParams();
        if (q) search.set('q', q);
        if (event) search.set('event', event);
        if (log) search.set('log', log);
        if (subjectType) search.set('subject_type', subjectType);
        if (subjectId) search.set('subject_id', subjectId);
        if (causerId) search.set('causer_id', causerId);
        if (nextPage > 1) search.set('page', String(nextPage));
        return search.toString();
    }

    const lastPage = Math.max(1, Math.ceil(total / perPage));

    return (
        <AdminLayout title="Audit log" active="audit-log">
            <section className={`${cardClass} overflow-hidden`}>
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <form
                        className="flex flex-wrap items-end gap-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            router.get(`/admin/audit-log?${params(1)}`, {}, { preserveScroll: true });
                        }}
                    >
                        {[
                            { label: 'Search description (this page)', value: q, set: setQ, placeholder: 'exported' },
                            { label: 'Event', value: event, set: setEvent, placeholder: 'updated' },
                            { label: 'Log', value: log, set: setLog, placeholder: 'admin' },
                            { label: 'Subject type', value: subjectType, set: setSubjectType, placeholder: 'order' },
                            { label: 'Subject ID', value: subjectId, set: setSubjectId, placeholder: '42' },
                            { label: 'Causer user ID', value: causerId, set: setCauserId, placeholder: '1' },
                        ].map((field) => (
                            <label key={field.label} className="grid gap-1 text-sm">
                                <span className="text-[var(--color-muted)]">{field.label}</span>
                                <input
                                    value={field.value}
                                    onChange={(e) => field.set(e.target.value)}
                                    className={inputClass}
                                    placeholder={field.placeholder}
                                />
                            </label>
                        ))}
                        <button type="submit" className={primaryButtonClass}>
                            Filter
                        </button>
                    </form>
                    <p className="mt-3 text-sm text-[var(--color-muted)]">
                        {total.toLocaleString()} entries match the structured filters. Text search narrows the page
                        shown.
                    </p>
                </div>
                <DataGrid
                    id="admin-audit-log"
                    rows={entries}
                    rowId={(entry) => entry.id}
                    emptyTitle="No entries match"
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'audit-log.csv',
                                    entries.filter((entry) => ids.includes(entry.id)),
                                    [
                                        { label: 'ID', value: (entry) => entry.id },
                                        { label: 'When', value: (entry) => entry.created_at },
                                        { label: 'Description', value: (entry) => entry.description },
                                        { label: 'Event', value: (entry) => entry.event ?? '' },
                                        { label: 'Log', value: (entry) => entry.log_name ?? '' },
                                        {
                                            label: 'Subject',
                                            value: (entry) =>
                                                entry.subject_type
                                                    ? `${entry.subject_type} #${entry.subject_id ?? ''}`
                                                    : '',
                                        },
                                        {
                                            label: 'Causer',
                                            value: (entry) =>
                                                entry.causer_type
                                                    ? `${entry.causer_type} #${entry.causer_id ?? ''}`
                                                    : 'system',
                                        },
                                        {
                                            label: 'Properties',
                                            value: (entry) =>
                                                entry.properties != null ? JSON.stringify(entry.properties) : '',
                                        },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'when',
                            label: 'When',
                            sortValue: (entry) => entry.created_at,
                            render: (entry) => (
                                <span className="whitespace-nowrap text-[var(--color-muted)]">{entry.created_at}</span>
                            ),
                        },
                        {
                            key: 'description',
                            label: 'Description',
                            sortValue: (entry) => entry.description,
                            render: (entry) => (
                                <>
                                    {entry.description}
                                    {entry.properties != null && (
                                        <details className="mt-1">
                                            <summary className="cursor-pointer text-xs text-[var(--color-moss)]">
                                                Properties
                                            </summary>
                                            <pre className="mt-1 max-w-xl overflow-x-auto rounded-[2px] bg-paper p-2 font-mono text-xs">
                                                {JSON.stringify(entry.properties, null, 2)}
                                            </pre>
                                        </details>
                                    )}
                                </>
                            ),
                        },
                        {
                            key: 'event',
                            label: 'Event',
                            hideOnMobile: true,
                            sortValue: (entry) => entry.event ?? '',
                            render: (entry) => entry.event ?? '—',
                        },
                        {
                            key: 'subject',
                            label: 'Subject',
                            hideOnMobile: true,
                            render: (entry) =>
                                entry.subject_type ? `${entry.subject_type} #${entry.subject_id ?? ''}` : '—',
                        },
                        {
                            key: 'causer',
                            label: 'Causer',
                            hideOnMobile: true,
                            render: (entry) =>
                                entry.causer_type ? `${entry.causer_type} #${entry.causer_id ?? ''}` : 'system',
                        },
                    ]}
                />
                <div className="flex items-center gap-3 border-t border-[var(--color-line)] px-6 py-4 text-sm">
                    {page > 1 && (
                        <Link href={`/admin/audit-log?${params(page - 1)}`} className={secondaryButtonClass}>
                            Previous
                        </Link>
                    )}
                    <span className="text-[var(--color-muted)]">
                        Page {page} of {lastPage}
                    </span>
                    {page < lastPage && (
                        <Link href={`/admin/audit-log?${params(page + 1)}`} className={secondaryButtonClass}>
                            Next
                        </Link>
                    )}
                </div>
            </section>
        </AdminLayout>
    );
}
