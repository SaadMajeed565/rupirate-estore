import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    LayoutDashboard,
    LogOut,
    Package,
    ReceiptText,
    Settings,
    Tags,
    TicketPercent,
    Users,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { PropsWithChildren, ReactNode } from 'react';
import type { SharedProps } from '../types';

type Props = PropsWithChildren<{ title: string; active?: string; actions?: ReactNode }>;

type NavItem = { href: string; key: string; label: string };

const groups: { label: string; items: NavItem[] }[] = [
    { label: 'Overview', items: [{ href: '/admin', key: 'dashboard', label: 'Dashboard' }] },
    {
        label: 'Catalog',
        items: [
            { href: '/admin/products', key: 'products', label: 'Products' },
            { href: '/admin/categories', key: 'categories', label: 'Categories' },
        ],
    },
    {
        label: 'Sales',
        items: [
            { href: '/admin/orders', key: 'orders', label: 'Orders' },
            { href: '/admin/coupons', key: 'coupons', label: 'Coupons' },
        ],
    },
    { label: 'Customers', items: [{ href: '/admin/customers', key: 'customers', label: 'Customers' }] },
    { label: 'Configuration', items: [{ href: '/admin/settings', key: 'settings', label: 'Settings' }] },
];

const navIcons: Record<string, LucideIcon> = {
    dashboard: LayoutDashboard,
    products: Package,
    categories: Tags,
    orders: ReceiptText,
    coupons: TicketPercent,
    customers: Users,
    settings: Settings,
};

export default function AdminLayout({ title, active = 'dashboard', actions, children }: Props) {
    const page = usePage<
        SharedProps & { status?: string | null } & { auth?: { user?: { name: string; email: string } | null } }
    >();
    const { name, status } = page.props as any;
    const user = page.props.auth?.user;
    const initials = (user?.name ?? 'A')
        .split(' ')
        .map((part: string) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();

    return (
        <div className="min-h-screen bg-[#f4f1eb] text-[var(--color-ink)]">
            <div className="lg:grid lg:min-h-screen lg:grid-cols-[264px_minmax(0,1fr)]">
                <aside className="border-b border-[var(--color-line)] bg-[#fbf8f3] lg:sticky lg:top-0 lg:flex lg:h-screen lg:flex-col lg:border-b-0 lg:border-r">
                    <div className="px-6 pt-7 pb-5">
                        <Link href="/" className="font-serif text-3xl tracking-tight">
                            {name}
                        </Link>
                        <p className="mt-2 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase">
                            Admin panel
                        </p>
                    </div>

                    <nav className="flex flex-1 flex-wrap gap-x-6 gap-y-4 px-3 pb-5 lg:block lg:overflow-y-auto">
                        {groups.map((group) => (
                            <div key={group.label} className="mb-5 lg:mb-6">
                                <p className="hidden px-3 pb-2 text-[10px] font-medium tracking-[0.18em] text-[var(--color-muted)] uppercase lg:block">
                                    {group.label}
                                </p>
                                <div className="flex flex-wrap gap-1 lg:block">
                                    {group.items.map((item) => {
                                        const isActive = active === item.key;
                                        const Icon = navIcons[item.key] ?? Settings;
                                        return (
                                            <Link
                                                key={item.key}
                                                href={item.href}
                                                className={`mb-1 flex items-center gap-2.5 rounded-[2px] px-3 py-2.5 text-sm transition ${
                                                    isActive
                                                        ? 'bg-white font-medium text-[var(--color-ink)] shadow-[inset_0_0_0_1px_#e6e1d9]'
                                                        : 'text-[var(--color-muted)] hover:bg-white/70 hover:text-[var(--color-ink)]'
                                                }`}
                                            >
                                                <Icon
                                                    size={16}
                                                    strokeWidth={1.7}
                                                    className={isActive ? 'text-[var(--color-moss)]' : ''}
                                                />
                                                {item.label}
                                            </Link>
                                        );
                                    })}
                                </div>
                            </div>
                        ))}
                    </nav>

                    <div className="hidden border-t border-[var(--color-line)] px-5 py-5 lg:block">
                        {user && (
                            <div className="flex items-center gap-3">
                                <span className="flex h-9 w-9 items-center justify-center rounded-full bg-[var(--color-moss)] text-xs font-medium text-white">
                                    {initials}
                                </span>
                                <div className="min-w-0">
                                    <p className="truncate text-sm font-medium text-[var(--color-ink)]">{user.name}</p>
                                    <p className="truncate text-xs text-[var(--color-muted)]">{user.email}</p>
                                </div>
                            </div>
                        )}
                        <button
                            onClick={() => router.post('/logout')}
                            className="mt-4 inline-flex w-full items-center justify-center gap-1.5 rounded-full border border-[var(--color-line)] px-4 py-2 text-xs text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                        >
                            <LogOut size={13} strokeWidth={1.8} />
                            Sign out
                        </button>
                    </div>
                </aside>

                <div className="min-w-0">
                    <header className="border-b border-[var(--color-line)] bg-[var(--color-paper)]/90 px-6 py-6 sm:px-8">
                        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
                            <div>
                                <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">
                                    Admin
                                </p>
                                <h1 className="mt-2 font-serif text-4xl tracking-tight">{title}</h1>
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                {actions}
                                <Link
                                    href="/"
                                    className="inline-flex items-center gap-1.5 rounded-full border border-[var(--color-line)] bg-white px-4 py-2.5 text-sm text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                                >
                                    <ArrowLeft size={15} strokeWidth={1.8} />
                                    Back to store
                                </Link>
                            </div>
                        </div>
                    </header>

                    <main className="px-6 py-8 sm:px-8">
                        {status && (
                            <div className="mb-6 rounded-[2px] border border-[#d7e8e2] bg-[#eef7f4] px-4 py-3 text-sm text-[#1f5f4f]">
                                {status}
                            </div>
                        )}
                        {children}
                    </main>
                </div>
            </div>
        </div>
    );
}
