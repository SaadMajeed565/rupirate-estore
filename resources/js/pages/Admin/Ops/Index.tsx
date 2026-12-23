import { Link, router, useForm } from '@inertiajs/react';
import { formatUnixDateTime } from '../../../lib/date';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import {
    cardClass,
    dangerButtonClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { opsTabs } from '../../../components/admin/hubs';

type BackupFile = { name: string; size_bytes: number; created_at_unix: number };
type Health = {
    status: string;
    checked_at: number;
    results: {
        name: string;
        status: string;
        message: string | null;
        meta: Record<string, string>;
        duration_ms: number;
    }[];
};
type KeyTotals = { key: string; count: number; average_duration_ms: number; max_duration_ms: number };
type Pulse = {
    since: number;
    routes: KeyTotals[];
    slow_routes: KeyTotals[];
    slow_queries: KeyTotals[];
    slow_jobs: KeyTotals[];
    exceptions: KeyTotals[];
    total_requests: number;
    total_exceptions: number;
} | null;
type QueueDepth = {
    connection: string;
    queue: string;
    pending: number | null;
    delayed: number | null;
    reserved: number | null;
};

function healthTone(status: string) {
    if (status === 'ok') return 'moss' as const;
    if (status === 'warning') return 'amber' as const;
    return 'clay' as const;
}

function TotalsTable({ title, rows }: { title: string; rows: KeyTotals[] }) {
    return (
        <div>
            <h3 className="font-medium">{title}</h3>
            {rows.length === 0 ? (
                <p className="mt-2 text-sm text-[var(--color-muted)]">Nothing recorded in this window.</p>
            ) : (
                <table className="mt-2 w-full text-left text-sm">
                    <tbody>
                        {rows.map((row) => (
                            <tr key={row.key} className="border-b border-sand">
                                <td className="max-w-md truncate px-2 py-1.5" title={row.key}>
                                    {row.key}
                                </td>
                                <td className="px-2 py-1.5 tabular-nums">{row.count}×</td>
                                <td className="px-2 py-1.5 tabular-nums text-[var(--color-muted)]">
                                    avg {row.average_duration_ms.toFixed(0)} ms · max {row.max_duration_ms} ms
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
        </div>
    );
}

export default function OpsIndex({
    tab,
    backups,
    backupSchedule,
    backupLastRunAt,
    health,
    pulse,
    queues,
    window: windowSeconds,
}: {
    tab: string;
    backups: BackupFile[];
    backupSchedule: string;
    backupLastRunAt: string | null;
    health: Health;
    pulse: Pulse;
    queues: QueueDepth[];
    window: number;
}) {
    const runForm = useForm({ only_db: false });
    const scheduleForm = useForm({ schedule: backupSchedule });

    return (
        <AdminLayout title="Backup & health" active="ops">
            <AdminTabs tabs={opsTabs} active={tab} label="Backup and health sections" />
            <div className="grid gap-6">
                {tab === 'health' && (
                    <section className={`${cardClass} p-6 sm:p-7`}>
                        <div className="flex flex-wrap items-center gap-3">
                            <h2 className="font-serif text-2xl tracking-tight">Health</h2>
                            <StatusBadge tone={healthTone(health.status)}>{health.status}</StatusBadge>
                            <span className="text-sm text-[var(--color-muted)]">
                                checked {formatUnixDateTime(health.checked_at)}
                            </span>
                        </div>
                        <ul className="mt-5 grid gap-3 md:grid-cols-3">
                            {health.results.map((result) => (
                                <li key={result.name} className="rounded-[2px] border border-[var(--color-line)] p-4">
                                    <div className="flex items-center gap-2">
                                        <p className="font-medium capitalize">{result.name}</p>
                                        <StatusBadge tone={healthTone(result.status)}>{result.status}</StatusBadge>
                                    </div>
                                    {result.message && (
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">{result.message}</p>
                                    )}
                                    <p className="mt-2 text-xs text-[var(--color-muted)]">{result.duration_ms} ms</p>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
                {tab === 'backups' && (
                    <section className={cardClass}>
                        <div className="p-6 sm:p-7">
                            <h2 className="font-serif text-2xl tracking-tight">Backups</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                Database and uploaded files, archived locally. Schedule runs at 02:00; retention cleanup
                                runs weekly.{' '}
                                {backupLastRunAt ? `Last run: ${backupLastRunAt}.` : 'No backup has run yet.'}
                            </p>
                            <div className="mt-5 flex flex-wrap items-end gap-6">
                                <form
                                    className="flex items-end gap-4"
                                    onSubmit={(e) => {
                                        e.preventDefault();
                                        runForm.post('/admin/ops/backups', { preserveScroll: true });
                                    }}
                                >
                                    <label className="flex cursor-pointer items-center gap-2 pb-2.5 text-sm">
                                        <input
                                            type="checkbox"
                                            className="h-4 w-4 accent-[var(--color-moss)]"
                                            checked={runForm.data.only_db}
                                            onChange={(e) => runForm.setData('only_db', e.target.checked)}
                                        />
                                        Database only
                                    </label>
                                    <button type="submit" disabled={runForm.processing} className={primaryButtonClass}>
                                        {runForm.processing ? 'Backing up...' : 'Run backup now'}
                                    </button>
                                </form>
                                <form
                                    className="flex items-end gap-3"
                                    onSubmit={(e) => {
                                        e.preventDefault();
                                        scheduleForm.post('/admin/ops/backup-schedule', { preserveScroll: true });
                                    }}
                                >
                                    <label className="grid gap-1 text-sm">
                                        <span className="text-[var(--color-muted)]">Schedule</span>
                                        <select
                                            value={scheduleForm.data.schedule}
                                            onChange={(e) => scheduleForm.setData('schedule', e.target.value)}
                                            className={selectClass}
                                        >
                                            <option value="off">Off</option>
                                            <option value="daily">Daily</option>
                                            <option value="weekly">Weekly</option>
                                        </select>
                                    </label>
                                    <button
                                        type="submit"
                                        disabled={scheduleForm.processing}
                                        className={secondaryButtonClass}
                                    >
                                        Save schedule
                                    </button>
                                </form>
                            </div>
                        </div>
                        <DataGrid
                            id="admin-ops-backups"
                            rows={backups.map((backup, index) => ({ ...backup, index }))}
                            rowId={(backup) => backup.index}
                            pageSize={15}
                            searchText={(backup) => backup.name}
                            searchPlaceholder="Search backups..."
                            emptyTitle="No backups on disk yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'backups.csv',
                                            backups.filter((_, index) => ids.includes(index)),
                                            [
                                                { label: 'Archive', value: (backup) => backup.name },
                                                {
                                                    label: 'Created',
                                                    value: (backup) =>
                                                        new Date(backup.created_at_unix * 1000).toISOString(),
                                                },
                                                { label: 'Size (bytes)', value: (backup) => backup.size_bytes },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'archive',
                                    label: 'Archive',
                                    sortValue: (backup) => backup.name,
                                    render: (backup) => <span className="font-mono text-[13px]">{backup.name}</span>,
                                },
                                {
                                    key: 'created',
                                    label: 'Created',
                                    hideOnMobile: true,
                                    sortValue: (backup) => backup.created_at_unix,
                                    render: (backup) => formatUnixDateTime(backup.created_at_unix),
                                },
                                {
                                    key: 'size',
                                    label: 'Size',
                                    hideOnMobile: true,
                                    sortValue: (backup) => backup.size_bytes,
                                    render: (backup) => (
                                        <span className="tabular-nums">
                                            {(backup.size_bytes / 1024).toLocaleString(undefined, {
                                                maximumFractionDigits: 1,
                                            })}{' '}
                                            KB
                                        </span>
                                    ),
                                },
                                {
                                    key: 'actions',
                                    label: 'Actions',
                                    align: 'right',
                                    render: (backup) => (
                                        <div className="flex justify-end gap-2">
                                            <a
                                                href={`/admin/ops/backups/${encodeURIComponent(backup.name)}/download`}
                                                className={secondaryButtonClass}
                                            >
                                                Download
                                            </a>
                                            <button
                                                type="button"
                                                className={dangerButtonClass}
                                                onClick={() => {
                                                    if (
                                                        confirm(`Delete backup ${backup.name}? This cannot be undone.`)
                                                    ) {
                                                        router.delete(
                                                            `/admin/ops/backups/${encodeURIComponent(backup.name)}`,
                                                            {
                                                                preserveScroll: true,
                                                            },
                                                        );
                                                    }
                                                }}
                                            >
                                                Delete
                                            </button>
                                        </div>
                                    ),
                                },
                            ]}
                        />
                    </section>
                )}
                {tab === 'health' && (
                    <section className={`${cardClass} p-6 sm:p-7`}>
                        <div className="flex flex-wrap items-center gap-4">
                            <h2 className="font-serif text-2xl tracking-tight">Pulse</h2>
                            <div className="flex gap-2">
                                {[
                                    { label: '1 hour', seconds: 3600 },
                                    { label: '24 hours', seconds: 86400 },
                                    { label: '7 days', seconds: 604800 },
                                ].map((option) => (
                                    <Link
                                        key={option.seconds}
                                        href={`/admin/ops?tab=health&window=${option.seconds}`}
                                        className={`rounded-full border px-3.5 py-1.5 text-sm ${
                                            windowSeconds === option.seconds
                                                ? 'border-[var(--color-moss)] bg-success-soft font-medium text-success'
                                                : 'border-[var(--color-line)] text-[var(--color-muted)]'
                                        }`}
                                    >
                                        {option.label}
                                    </Link>
                                ))}
                            </div>
                        </div>
                        {pulse ? (
                            <>
                                <p className="mt-3 text-sm text-[var(--color-muted)]">
                                    {pulse.total_requests.toLocaleString()} requests ·{' '}
                                    {pulse.total_exceptions.toLocaleString()} exceptions in window. Operational signal,
                                    not an audit log.
                                </p>
                                <div className="mt-5 grid gap-6 lg:grid-cols-2">
                                    <TotalsTable title="Busiest routes" rows={pulse.routes} />
                                    <TotalsTable title="Slowest routes" rows={pulse.slow_routes} />
                                    <TotalsTable title="Slow queries" rows={pulse.slow_queries} />
                                    <TotalsTable title="Slow jobs" rows={pulse.slow_jobs} />
                                    <TotalsTable title="Exceptions" rows={pulse.exceptions} />
                                    <div>
                                        <h3 className="font-medium">Queues</h3>
                                        {queues.length === 0 ? (
                                            <p className="mt-2 text-sm text-[var(--color-muted)]">No watched queues.</p>
                                        ) : (
                                            <table className="mt-2 w-full text-left text-sm">
                                                <tbody>
                                                    {queues.map((queue) => (
                                                        <tr
                                                            key={`${queue.connection}-${queue.queue}`}
                                                            className="border-b border-sand"
                                                        >
                                                            <td className="px-2 py-1.5">
                                                                {queue.connection} / {queue.queue}
                                                            </td>
                                                            <td className="px-2 py-1.5 tabular-nums text-[var(--color-muted)]">
                                                                {queue.pending ?? '—'} pending · {queue.delayed ?? '—'}{' '}
                                                                delayed · {queue.reserved ?? '—'} running
                                                            </td>
                                                        </tr>
                                                    ))}
                                                </tbody>
                                            </table>
                                        )}
                                    </div>
                                </div>
                            </>
                        ) : (
                            <p className="mt-3 text-sm text-[var(--color-muted)]">Pulse summary unavailable.</p>
                        )}
                    </section>
                )}
            </div>
        </AdminLayout>
    );
}
