import { Link, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    Award,
    Building2,
    CalendarClock,
    Download,
    FileText,
    Gift,
    Heart,
    Store,
    LayoutDashboard,
    MapPin,
    ReceiptText,
    RefreshCw,
    ShieldCheck,
    UserRound,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useState } from 'react';
import type { PropsWithChildren } from 'react';
import type { SharedProps } from '../types';

type Props = PropsWithChildren<{ title: string; active?: string }>;

const nav: { href: string; key: string; label: string; icon: LucideIcon }[] = [
    { href: '/account', key: 'dashboard', label: 'Overview', icon: LayoutDashboard },
    { href: '/account/orders', key: 'orders', label: 'My orders', icon: ReceiptText },
    { href: '/account/downloads', key: 'downloads', label: 'My downloads', icon: Download },
    { href: '/account/bookings', key: 'bookings', label: 'My bookings', icon: CalendarClock },
    { href: '/account/subscriptions', key: 'subscriptions', label: 'Subscriptions', icon: RefreshCw },
    { href: '/account/gift-cards', key: 'gift-cards', label: 'Gift cards', icon: Gift },
    { href: '/account/loyalty', key: 'loyalty', label: 'Loyalty points', icon: Award },
    { href: '/account/company', key: 'company', label: 'Company', icon: Building2 },
    { href: '/account/quotes', key: 'quotes', label: 'Quotes', icon: FileText },
    { href: '/seller', key: 'seller', label: 'Seller dashboard', icon: Store },
    { href: '/account/wishlist', key: 'wishlist', label: 'Wishlist', icon: Heart },
    { href: '/account/addresses', key: 'addresses', label: 'Address book', icon: MapPin },
    { href: '/account/profile', key: 'profile', label: 'Profile', icon: UserRound },
    { href: '/account/security', key: 'security', label: 'Security', icon: ShieldCheck },
    { href: '/account/privacy', key: 'privacy', label: 'Privacy', icon: ShieldCheck },
];

export default function AccountLayout({ title, active = 'dashboard', children }: Props) {
    const page = usePage<
        SharedProps & { status?: string | null } & { account?: { name: string; email: string; role: string } }
    >();
    const { name, status, theme } = page.props as any;
    const account = page.props.account;
    const [menuOpen, setMenuOpen] = useState(false);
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
              '--radius-theme': theme.radius,
          } as React.CSSProperties)
        : undefined;
    return (
        <div
            data-theme={theme?.code || 'atelier'}
            data-headings={theme?.headings || 'serif'}
            style={themeStyle}
            className="min-h-screen bg-[var(--color-sand)] text-[var(--color-ink)]"
        >
            <div className="grid min-h-screen lg:h-screen lg:h-dvh lg:overflow-hidden lg:grid-cols-[280px_1fr]">
                <aside className="border-b border-[var(--color-line)] bg-[#fbf8f3] lg:h-screen lg:overflow-y-auto lg:border-b-0 lg:border-r">
                    <div className="flex items-start justify-between px-6 py-7">
                        <div>
                            <Link href="/" className="font-serif text-3xl tracking-tight">
                                {theme?.logoText || name}
                            </Link>
                            <p className="mt-2 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase">
                                Customer panel
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => setMenuOpen((open) => !open)}
                            aria-expanded={menuOpen}
                            className="rounded-full border border-[var(--color-line)] bg-white px-4 py-2 text-sm lg:hidden"
                        >
                            {menuOpen ? 'Close' : 'Menu'}
                        </button>
                    </div>
                    <nav className={`px-3 pb-6 ${menuOpen ? 'block' : 'hidden'} lg:block`}>
                        <p className="px-3 pb-2 text-[10px] font-medium tracking-[0.18em] text-[var(--color-muted)] uppercase">
                            Account
                        </p>
                        {nav.map((item) => {
                            const Icon = item.icon;
                            const isActive = active === item.key;
                            return (
                                <Link
                                    key={item.key}
                                    href={item.href}
                                    className={`mb-1 flex items-center gap-2.5 rounded-[2px] px-3 py-2.5 text-sm transition ${isActive ? 'bg-white font-medium text-[var(--color-ink)] shadow-[inset_0_0_0_1px_#e6e1d9]' : 'text-[var(--color-muted)] hover:bg-white/70 hover:text-[var(--color-ink)]'}`}
                                >
                                    <Icon
                                        size={16}
                                        strokeWidth={1.7}
                                        className={isActive ? 'text-[var(--color-moss)]' : ''}
                                    />
                                    <span>{item.label}</span>
                                </Link>
                            );
                        })}
                    </nav>
                    <div
                        className={`border-t border-[var(--color-line)] px-6 py-6 ${menuOpen ? 'block' : 'hidden'} lg:block`}
                    >
                        {account && (
                            <div className="mb-5">
                                <p className="text-sm font-medium text-[var(--color-ink)]">{account.name}</p>
                                <p className="mt-1 text-xs text-[var(--color-muted)]">{account.email}</p>
                            </div>
                        )}
                    </div>
                </aside>
                <div className="min-w-0 lg:h-screen lg:overflow-y-auto">
                    <header className="flex flex-col gap-4 border-b border-[var(--color-line)] bg-[var(--color-paper)]/90 px-6 py-6 sm:flex-row sm:items-end sm:justify-between sm:px-8">
                        <div>
                            <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Account</p>
                            <h1 className="mt-2 font-serif text-4xl tracking-tight">{title}</h1>
                        </div>
                        <Link
                            href="/"
                            className="inline-flex items-center gap-1.5 text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                        >
                            <ArrowLeft size={15} strokeWidth={1.8} />
                            Back to store
                        </Link>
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
