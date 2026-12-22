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
    BarChart3,
    FileUp,
    HeartPulse,
    ScrollText,
    ShieldCheck,
    ChevronDown,
    Search,
    CalendarCheck,
    RefreshCw,
    Gift,
    Star,
    Building2,
    FileText,
    Store,
    Mail,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { PropsWithChildren, ReactNode } from 'react';
import type { SharedProps } from '../types';

type Props = PropsWithChildren<{ title: string; active?: string; actions?: ReactNode }>;

type NavItem = { href: string; key: string; label: string };

// 34 nav items in 9 merchant-job groups (marketplace queues split out) (was 47 in 9, with an
// "Extensions" build-history group). Merged hubs carry one item and
// tab between their old pages; see components/admin/hubs.ts.
const groups: { label: string; items: NavItem[] }[] = [
    { label: 'Overview', items: [{ href: '/admin', key: 'dashboard', label: 'Dashboard' }] },
    {
        label: 'Catalog',
        items: [
            { href: '/admin/products', key: 'products', label: 'Products' },
            { href: '/admin/categories', key: 'categories', label: 'Categories' },
            { href: '/admin/brands', key: 'brands', label: 'Brands' },
            { href: '/admin/catalog-structure', key: 'catalog-structure', label: 'Catalog structure' },
        ],
    },
    {
        label: 'Sales',
        items: [
            { href: '/admin/orders', key: 'orders', label: 'Orders' },
            { href: '/admin/inventory', key: 'inventory', label: 'Inventory' },
            { href: '/admin/bookings', key: 'bookings', label: 'Bookings' },
            { href: '/admin/subscriptions', key: 'subscriptions', label: 'Subscriptions' },
            { href: '/admin/gift-cards', key: 'gift-cards', label: 'Gift cards' },
            { href: '/admin/promotions', key: 'promotions', label: 'Promotions & pricing' },
        ],
    },
    {
        label: 'Customers',
        items: [
            { href: '/admin/customers', key: 'customers', label: 'Customers' },
            { href: '/admin/customer-groups', key: 'customer-groups', label: 'Customer groups' },
            { href: '/admin/reviews', key: 'reviews', label: 'Reviews' },
            { href: '/admin/loyalty', key: 'loyalty', label: 'Loyalty' },
        ],
    },
    {
        label: 'B2B',
        items: [
            { href: '/admin/companies', key: 'companies', label: 'Companies' },
            { href: '/admin/quotes', key: 'quotes', label: 'Quotes' },
        ],
    },
    {
        label: 'Marketplace',
        items: [
            { href: '/admin/marketplace/sellers', key: 'marketplace-sellers', label: 'Sellers' },
            { href: '/admin/marketplace/approvals', key: 'marketplace-approvals', label: 'Product approvals' },
            { href: '/admin/marketplace/payouts', key: 'marketplace-payouts', label: 'Payouts' },
        ],
    },
    {
        label: 'Content & marketing',
        items: [
            { href: '/admin/content', key: 'content', label: 'Content & appearance' },
            { href: '/admin/email', key: 'email', label: 'Email' },
            { href: '/admin/search-seo', key: 'search-seo', label: 'Search & SEO' },
        ],
    },
    {
        label: 'Operations',
        items: [
            { href: '/admin/reports', key: 'reports', label: 'Reports' },
            { href: '/admin/import-export', key: 'import-export', label: 'Import / export' },
            { href: '/admin/roles', key: 'roles', label: 'Roles & permissions' },
            { href: '/admin/audit-log', key: 'audit-log', label: 'Audit log' },
            { href: '/admin/ops', key: 'ops', label: 'Backup & health' },
            { href: '/admin/developers', key: 'developers', label: 'Developers' },
        ],
    },
    {
        label: 'Configuration',
        items: [
            { href: '/admin/markets', key: 'markets', label: 'Markets' },
            { href: '/admin/shipping', key: 'shipping', label: 'Shipping' },
            { href: '/admin/tax', key: 'tax', label: 'Tax' },
            { href: '/admin/payments', key: 'payments', label: 'Payment methods' },
            { href: '/admin/settings', key: 'settings', label: 'Settings' },
        ],
    },
];

const navIcons: Record<string, LucideIcon> = {
    dashboard: LayoutDashboard,
    products: Package,
    categories: Tags,
    brands: Award,
    'catalog-structure': SlidersHorizontal,
    orders: ReceiptText,
    inventory: Package,
    bookings: CalendarCheck,
    subscriptions: RefreshCw,
    'gift-cards': Gift,
    promotions: TicketPercent,
    customers: Users,
    'customer-groups': Users,
    reviews: Star,
    loyalty: Award,
    companies: Building2,
    quotes: FileText,
    'marketplace-sellers': Store,
    'marketplace-approvals': Package,
    'marketplace-payouts': CreditCard,
    content: Layers,
    email: Mail,
    'search-seo': Search,
    reports: BarChart3,
    'import-export': FileUp,
    roles: ShieldCheck,
    'audit-log': ScrollText,
    ops: HeartPulse,
    developers: KeyRound,
    markets: Globe,
    shipping: Truck,
    tax: TicketPercent,
    payments: CreditCard,
    settings: Settings,
};


type SearchResult = { kind: string; label: string; detail: string; href: string };

function AdminSearch() {
    const [query, setQuery] = useState('');
    const [results, setResults] = useState<SearchResult[]>([]);
    const [open, setOpen] = useState(false);
    const [highlight, setHighlight] = useState(0);
    const inputRef = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                inputRef.current?.focus();
            }
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, []);

    useEffect(() => {
        if (query.trim().length < 2) {
            setResults([]);
            return;
        }
        const timer = setTimeout(() => {
            fetch(`/admin/search?q=${encodeURIComponent(query.trim())}`, {
                headers: { Accept: 'application/json' },
            })
                .then((response) => (response.ok ? response.json() : { results: [] }))
                .then((data) => {
                    setResults(data.results ?? []);
                    setHighlight(0);
                    setOpen(true);
                })
                .catch(() => setResults([]));
        }, 200);
        return () => clearTimeout(timer);
    }, [query]);

    const go = (result: SearchResult) => {
        setOpen(false);
        setQuery('');
        router.visit(result.href);
    };

    return (
        <div className="relative w-full max-w-md">
            <label className="sr-only" htmlFor="admin-global-search">
                Search orders, products, customers
            </label>
            <Search
                size={16}
                strokeWidth={1.8}
                className="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-[var(--color-muted)]"
            />
            <input
                id="admin-global-search"
                ref={inputRef}
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                onFocus={() => results.length > 0 && setOpen(true)}
                onBlur={() => setTimeout(() => setOpen(false), 150)}
                onKeyDown={(event) => {
                    if (event.key === 'ArrowDown') {
                        event.preventDefault();
                        setHighlight((value) => Math.min(value + 1, results.length - 1));
                    } else if (event.key === 'ArrowUp') {
                        event.preventDefault();
                        setHighlight((value) => Math.max(value - 1, 0));
                    } else if (event.key === 'Enter' && results[highlight]) {
                        event.preventDefault();
                        go(results[highlight]);
                    } else if (event.key === 'Escape') {
                        setOpen(false);
                    }
                }}
                placeholder="Search orders, products, customers…"
                role="combobox"
                aria-expanded={open}
                aria-controls="admin-search-results"
                className="w-full rounded-[2px] border border-[var(--color-line)] bg-surface py-2.5 pr-14 pl-10 text-sm text-[var(--color-ink)] placeholder:text-[var(--color-muted)] focus:border-[var(--color-moss)]"
            />
            <kbd className="pointer-events-none absolute top-1/2 right-3 hidden -translate-y-1/2 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-sand)] px-1.5 py-0.5 text-[10px] text-[var(--color-muted)] sm:block">
                Ctrl K
            </kbd>
            {open && query.trim().length >= 2 && (
                <div
                    id="admin-search-results"
                    role="listbox"
                    className="absolute right-0 left-0 z-30 mt-2 overflow-hidden rounded-[2px] border border-[var(--color-line)] bg-surface shadow-lg"
                >
                    {results.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-[var(--color-muted)]">
                            No matches for “{query.trim()}”.
                        </p>
                    ) : (
                        results.map((result, index) => (
                            <button
                                key={`${result.href}-${index}`}
                                type="button"
                                role="option"
                                aria-selected={index === highlight}
                                onMouseEnter={() => setHighlight(index)}
                                onClick={() => go(result)}
                                className={`flex w-full items-center gap-3 px-4 py-2.5 text-left text-sm ${
                                    index === highlight ? 'bg-[var(--color-sand)]' : 'bg-surface'
                                }`}
                            >
                                <span className="w-16 shrink-0 text-[10px] font-medium tracking-[0.14em] text-[var(--color-moss)] uppercase">
                                    {result.kind}
                                </span>
                                <span className="min-w-0">
                                    <span className="block truncate font-medium text-[var(--color-ink)]">
                                        {result.label}
                                    </span>
                                    <span className="block truncate text-xs text-[var(--color-muted)]">
                                        {result.detail}
                                    </span>
                                </span>
                            </button>
                        ))
                    )}
                </div>
            )}
        </div>
    );
}

export default function AdminLayout({ title, active = 'dashboard', actions, children }: Props) {
    const page = usePage<
        SharedProps & { status?: string | null } & { auth?: { user?: { name: string; email: string } | null } }
    >();
    const { name, status, theme } = page.props as any;
    const tokens = theme?.tokens;
    const themeStyle = tokens
        ? ({
              '--color-ink': tokens.ink,
              '--color-muted': tokens.muted,
              '--color-paper': tokens.paper,
              '--color-sand': tokens.sand,
              '--color-line': tokens.line,
              '--color-moss': tokens.moss,
              '--color-moss-dark': tokens.mossDark,
              '--color-clay': tokens.clay,
              '--color-surface': tokens.surface,
              '--color-panel': tokens.panel,
              '--color-canvas': tokens.canvas,
              '--radius-theme': theme.radius,
          } as React.CSSProperties)
        : undefined;
    const [navOpen, setNavOpen] = useState(false);
    const badges = page.props.adminBadges ?? {};
    const [collapsed, setCollapsed] = useState<Record<string, boolean>>(() => {
        try {
            return JSON.parse(window.localStorage.getItem('admin-nav-collapsed') ?? '{}');
        } catch {
            return {};
        }
    });
    const toggleGroup = (label: string, isOpen: boolean) => {
        setCollapsed((current) => {
            const next = { ...current, [label]: isOpen };
            try {
                window.localStorage.setItem('admin-nav-collapsed', JSON.stringify(next));
            } catch {
                // storage unavailable; collapse still works for the session
            }
            return next;
        });
    };
    const user = page.props.auth?.user;
    const initials = (user?.name ?? 'A')
        .split(' ')
        .map((part: string) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();

    return (
        <div data-admin data-theme={theme?.code || 'atelier'} style={themeStyle} className="min-h-screen bg-canvas text-[var(--color-ink)]">
            <div className="lg:grid lg:min-h-screen lg:h-screen lg:h-dvh lg:overflow-hidden lg:grid-cols-[264px_minmax(0,1fr)]">
                <aside className="border-b border-[var(--color-line)] bg-panel lg:sticky lg:top-0 lg:flex lg:h-screen lg:overflow-y-auto lg:flex-col lg:border-b-0 lg:border-r">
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
                            className="rounded-full border border-[var(--color-line)] bg-surface px-4 py-2 text-sm text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)] lg:hidden"
                        >
                            {navOpen ? 'Close menu' : 'Menu'}
                        </button>
                    </div>

                    <nav
                        className={`${navOpen ? 'block' : 'hidden'} flex-1 px-3 pb-5 lg:block`}
                        aria-label="Admin"
                    >
                        {groups.map((group) => {
                            const groupBadge = group.items.reduce(
                                (sum, item) => sum + (badges[item.key] ?? 0),
                                0,
                            );
                            const hasActive = group.items.some((item) => active === item.key);
                            const defaultOpen = ['Overview', 'Catalog', 'Sales', 'Customers'].includes(
                                group.label,
                            );
                            const isOpen = hasActive || !(collapsed[group.label] ?? !defaultOpen);
                            return (
                                <div key={group.label} className="mb-2 lg:mb-3">
                                    <button
                                        type="button"
                                        aria-expanded={isOpen}
                                        onClick={() => toggleGroup(group.label, isOpen)}
                                        className="flex w-full items-center gap-2 rounded-[2px] px-3 py-2 text-left text-[10px] font-medium tracking-[0.18em] text-[var(--color-muted)] uppercase transition hover:text-[var(--color-ink)] focus-visible:outline-2 focus-visible:outline-[var(--color-moss)]"
                                    >
                                        <ChevronDown
                                            size={13}
                                            strokeWidth={1.8}
                                            className={`shrink-0 transition-transform ${isOpen ? '' : '-rotate-90'}`}
                                        />
                                        <span className="flex-1">{group.label}</span>
                                        {!isOpen && groupBadge > 0 && (
                                            <span
                                                aria-label={`${groupBadge} pending`}
                                                className="rounded-full bg-[var(--color-clay)] px-1.5 py-0.5 text-[10px] font-medium tracking-normal text-white normal-case"
                                            >
                                                {groupBadge}
                                            </span>
                                        )}
                                    </button>
                                    {isOpen && (
                                        <div>
                                            {group.items.map((item) => {
                                                const isActive = active === item.key;
                                                const Icon = navIcons[item.key] ?? Settings;
                                                const badge = badges[item.key] ?? 0;
                                                return (
                                                    <Link
                                                        key={item.key}
                                                        href={item.href}
                                                        aria-current={isActive ? 'page' : undefined}
                                                        className={`mb-1 flex items-center gap-2.5 rounded-[2px] px-3 py-2.5 text-sm transition ${
                                                            isActive
                                                                ? 'bg-surface font-medium text-[var(--color-ink)] shadow-[inset_0_0_0_1px_var(--color-line)]'
                                                                : 'text-[var(--color-muted)] hover:bg-surface/70 hover:text-[var(--color-ink)]'
                                                        }`}
                                                    >
                                                        <Icon
                                                            size={16}
                                                            strokeWidth={1.7}
                                                            className={isActive ? 'text-[var(--color-moss)]' : ''}
                                                        />
                                                        <span className="flex-1">{item.label}</span>
                                                        {badge > 0 && (
                                                            <span
                                                                aria-label={`${badge} pending`}
                                                                className="rounded-full bg-[var(--color-clay)] px-1.5 py-0.5 text-[10px] font-medium text-white"
                                                            >
                                                                {badge}
                                                            </span>
                                                        )}
                                                    </Link>
                                                );
                                            })}
                                        </div>
                                    )}
                                </div>
                            );
                        })}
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
                        <div className="mb-5">
                            <AdminSearch />
                        </div>
                        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
                            <div>
                                <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">
                                    Admin
                                </p>
                                <h1 className="admin-page-title mt-2 font-serif text-4xl tracking-tight">{title}</h1>
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                {actions}
                                <Link
                                    href="/"
                                    className="inline-flex items-center gap-1.5 rounded-full border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                                >
                                    <ArrowLeft size={15} strokeWidth={1.8} />
                                    Back to store
                                </Link>
                            </div>
                        </div>
                    </header>

                    <main className="px-5 py-6 sm:px-8">
                        {status && (
                            <div className="mb-6 rounded-[2px] border border-success-line bg-success-soft px-4 py-3 text-sm text-success">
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
