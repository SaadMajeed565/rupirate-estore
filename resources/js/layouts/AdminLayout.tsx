import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    Award,
    Layers,
    LayoutDashboard,
    LogOut,
    Package,
    CreditCard,
    Globe,
    ReceiptText,
    Settings,
    Truck,
    SlidersHorizontal,
    Tags,
    TicketPercent,
    Users,
    KeyRound,
    Webhook,
    BookOpen,
    BarChart3,
    Bell,
    FileUp,
    HeartPulse,
    ScrollText,
    ShieldCheck,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useState } from 'react';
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
            { href: '/admin/brands', key: 'brands', label: 'Brands' },
            { href: '/admin/attributes', key: 'attributes', label: 'Attributes' },
            { href: '/admin/families', key: 'families', label: 'Attribute families' },
        ],
    },
    {
        label: 'Sales',
        items: [
            { href: '/admin/orders', key: 'orders', label: 'Orders' },
            { href: '/admin/inventory', key: 'inventory', label: 'Inventory' },
            { href: '/admin/coupons', key: 'coupons', label: 'Coupons' },
        ],
    },
    {
        label: 'Extensions',
        items: [
            { href: '/admin/extensions/bookings', key: 'extensions-bookings', label: 'Bookings' },
            { href: '/admin/extensions/subscriptions', key: 'extensions-subscriptions', label: 'Subscriptions' },
            { href: '/admin/extensions/gift-cards', key: 'extensions-gift-cards', label: 'Gift cards' },
            { href: '/admin/extensions/loyalty', key: 'extensions-loyalty', label: 'Loyalty' },
            { href: '/admin/extensions/companies', key: 'extensions-companies', label: 'Companies' },
            { href: '/admin/extensions/quotes', key: 'extensions-quotes', label: 'Quotes' },
            { href: '/admin/extensions/tier-prices', key: 'extensions-tier-prices', label: 'Tier prices' },
            { href: '/admin/extensions/marketplace', key: 'extensions-marketplace', label: 'Marketplace' },
        ],
    },
    {
        label: 'Customers',
        items: [
            { href: '/admin/customers', key: 'customers', label: 'Customers' },
            { href: '/admin/customer-groups', key: 'customer-groups', label: 'Customer groups' },
            { href: '/admin/reviews', key: 'reviews', label: 'Reviews' },
            { href: '/admin/deletion-requests', key: 'deletion-requests', label: 'Deletion requests' },
        ],
    },
    {
        label: 'Marketing',
        items: [
            { href: '/admin/marketing/rules', key: 'marketing-rules', label: 'Price rules' },
            { href: '/admin/marketing/pages', key: 'marketing-pages', label: 'CMS pages' },
            { href: '/admin/marketing/blocks', key: 'marketing-blocks', label: 'CMS blocks' },
            { href: '/admin/marketing/banners', key: 'marketing-banners', label: 'Banners' },
            { href: '/admin/marketing/subscribers', key: 'marketing-subscribers', label: 'Subscribers' },
            { href: '/admin/marketing/campaigns', key: 'marketing-campaigns', label: 'Campaigns' },
            { href: '/admin/marketing/search', key: 'marketing-search', label: 'Search' },
            { href: '/admin/marketing/rewrites', key: 'marketing-rewrites', label: 'URL rewrites' },
        ],
    },
    {
        label: 'Operations',
        items: [
            { href: '/admin/notifications', key: 'notifications', label: 'Notifications' },
            { href: '/admin/reports', key: 'reports', label: 'Reports' },
            { href: '/admin/import-export', key: 'import-export', label: 'Import / export' },
            { href: '/admin/roles', key: 'roles', label: 'Roles & permissions' },
            { href: '/admin/audit-log', key: 'audit-log', label: 'Audit log' },
            { href: '/admin/ops', key: 'ops', label: 'Backup & health' },
        ],
    },
    {
        label: 'Developers',
        items: [
            { href: '/admin/api-tokens', key: 'api-tokens', label: 'API tokens' },
            { href: '/admin/webhooks', key: 'webhooks', label: 'Webhooks' },
            { href: '/admin/api-docs', key: 'api-docs', label: 'API reference' },
        ],
    },
    {
        label: 'Configuration',
        items: [
            { href: '/admin/channels', key: 'channels', label: 'Channels' },
            { href: '/admin/locales', key: 'locales', label: 'Locales' },
            { href: '/admin/currencies', key: 'currencies', label: 'Currencies' },
            { href: '/admin/tax', key: 'tax', label: 'Tax' },
            { href: '/admin/shipping', key: 'shipping', label: 'Shipping methods' },
            { href: '/admin/shipping-zones', key: 'shipping-zones', label: 'Shipping zones' },
            { href: '/admin/payments', key: 'payments', label: 'Payment methods' },
            { href: '/admin/themes', key: 'themes', label: 'Themes' },
            { href: '/admin/settings', key: 'settings', label: 'Settings' },
        ],
    },
];

const navIcons: Record<string, LucideIcon> = {
    dashboard: LayoutDashboard,
    products: Package,
    categories: Tags,
    brands: Award,
    attributes: SlidersHorizontal,
    families: Layers,
    orders: ReceiptText,
    inventory: Package,
    coupons: TicketPercent,
    customers: Users,
    settings: Settings,
    channels: Layers,
    locales: Tags,
    currencies: ReceiptText,
    tax: TicketPercent,
    shipping: Truck,
    'shipping-zones': Globe,
    payments: CreditCard,
    'marketing-rules': TicketPercent,
    'marketing-pages': Layers,
    'marketing-blocks': Layers,
    'marketing-banners': Award,
    'marketing-subscribers': Users,
    'marketing-campaigns': ReceiptText,
    'marketing-search': SlidersHorizontal,
    'marketing-rewrites': Globe,
    'api-tokens': KeyRound,
    webhooks: Webhook,
    'api-docs': BookOpen,
    notifications: Bell,
    reports: BarChart3,
    'import-export': FileUp,
    roles: ShieldCheck,
    'audit-log': ScrollText,
    ops: HeartPulse,
};

export default function AdminLayout({ title, active = 'dashboard', actions, children }: Props) {
    const page = usePage<
        SharedProps & { status?: string | null } & { auth?: { user?: { name: string; email: string } | null } }
    >();
    const { name, status } = page.props as any;
    const [navOpen, setNavOpen] = useState(false);
    const user = page.props.auth?.user;
    const initials = (user?.name ?? 'A')
        .split(' ')
        .map((part: string) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();

    return (
        <div className="min-h-screen bg-[#f4f1eb] text-[var(--color-ink)]">
            <div className="lg:grid lg:min-h-screen lg:h-screen lg:h-dvh lg:overflow-hidden lg:grid-cols-[264px_minmax(0,1fr)]">
                <aside className="border-b border-[var(--color-line)] bg-[#fbf8f3] lg:sticky lg:top-0 lg:flex lg:h-screen lg:overflow-y-auto lg:flex-col lg:border-b-0 lg:border-r">
                    <div className="flex items-start justify-between px-6 pt-7 pb-5">
                        <div>
                            <Link href="/" className="font-serif text-3xl tracking-tight">
                                {name}
                            </Link>
                            <p className="mt-2 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase">
                                Admin panel
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => setNavOpen((open) => !open)}
                            aria-expanded={navOpen}
                            className="rounded-full border border-[var(--color-line)] bg-white px-4 py-2 text-sm text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)] lg:hidden"
                        >
                            {navOpen ? 'Close menu' : 'Menu'}
                        </button>
                    </div>

                    <nav
                        className={`${navOpen ? 'flex' : 'hidden'} flex-1 flex-wrap gap-x-6 gap-y-4 px-3 pb-5 lg:block`}
                    >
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

                <div className="min-w-0 lg:h-screen lg:overflow-y-auto">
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
