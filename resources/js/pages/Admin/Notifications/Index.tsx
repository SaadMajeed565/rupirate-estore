import { Link, router } from '@inertiajs/react';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type AdminNotification = {
    id: number;
    kind: string;
    title: string;
    body: string;
    url: string | null;
    read_at: string | null;
    created_at: string;
};

const kindTone: Record<string, 'moss' | 'amber' | 'sky' | 'clay' | 'slate'> = {
    new_order: 'moss',
    low_stock: 'amber',
    return_request: 'sky',
    import: 'slate',
    backup: 'slate',
};

export default function NotificationsIndex({
    notifications,
    unread,
}: {
    notifications: AdminNotification[];
    unread: number;
}) {
    return (
        <AdminLayout
            title="Notifications"
            active="notifications"
            actions={
                unread > 0 ? (
                    <button
                        type="button"
                        onClick={() => router.post('/admin/notifications/read-all', {}, { preserveScroll: true })}
                        className={secondaryButtonClass}
                    >
                        Mark all read ({unread})
                    </button>
                ) : undefined
            }
        >
            <section className={`${cardClass} p-6 sm:p-7`}>
                <p className="text-sm text-[var(--color-muted)]">
                    New orders, low stock, return requests, imports and backups for your account. Read state is personal
                    to you.
                </p>
                {notifications.length === 0 ? (
                    <p className="mt-5 text-sm text-[var(--color-muted)]">Nothing yet.</p>
                ) : (
                    <ul className="mt-5 grid gap-3">
                        {notifications.map((notification) => (
                            <li
                                key={notification.id}
                                className={`rounded-[2px] border p-4 ${
                                    notification.read_at
                                        ? 'border-[var(--color-line)] opacity-75'
                                        : 'border-[#d7e5df] bg-[#f3f8f6]'
                                }`}
                            >
                                <div className="flex flex-wrap items-center gap-3">
                                    <StatusBadge tone={kindTone[notification.kind] ?? 'slate'}>
                                        {notification.kind.replaceAll('_', ' ')}
                                    </StatusBadge>
                                    <p className="font-medium">{notification.title}</p>
                                    <span className="text-xs text-[var(--color-muted)]">
                                        {notification.read_at ? 'read' : 'unread'} · {notification.created_at}
                                    </span>
                                </div>
                                <p className="mt-2 text-sm text-[var(--color-muted)]">{notification.body}</p>
                                <div className="mt-3 flex gap-2">
                                    {notification.url && (
                                        <Link href={notification.url} className={secondaryButtonClass}>
                                            Open
                                        </Link>
                                    )}
                                    {!notification.read_at && (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(`/admin/notifications/${notification.id}/read`, {}, { preserveScroll: true })
                                            }
                                            className={secondaryButtonClass}
                                        >
                                            Mark read
                                        </button>
                                    )}
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AdminLayout>
    );
}
