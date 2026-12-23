import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Menu, Scale, Search, ShoppingBag, Truck, UserRound, X } from 'lucide-react';
import type { PropsWithChildren } from 'react';
import InstallPrompt from '../components/InstallPrompt';
import { formatMoney } from '../lib/money';
import type { SharedProps } from '../types';

export default function StoreLayout({ children }: PropsWithChildren) {
    const {
        name,
        cart,
        status,
        currency,
        exchangeRate,
        locale,
        direction,
        locales,
        currencies,
        freeShippingOverCents,
        compareCount,
        cookieConsent,
        footerPages,
        navCategories = [],
        giftCardSlug,
        theme,
    } = usePage<SharedProps>().props;
    const [menuOpen, setMenuOpen] = useState(false);
    const [searchQuery, setSearchQuery] = useState('');
    const [customizing, setCustomizing] = useState(false);
    const [analytics, setAnalytics] = useState(false);
    const [marketing, setMarketing] = useState(false);
    const [newsletterEmail, setNewsletterEmail] = useState('');

    function saveConsent(nextAnalytics: boolean, nextMarketing: boolean) {
        router.post('/cookie-consent', {
            analytics: nextAnalytics,
            marketing: nextMarketing,
            redirect_to: window.location.pathname + window.location.search,
        });
    }

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = direction;
    }, [locale, direction]);

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        setMenuOpen(false);
        router.get('/products', searchQuery.trim() ? { q: searchQuery.trim() } : {});
    }

    const discoveryLinks = [
        { href: '/products', label: 'Shop all' },
        ...navCategories.map((category) => ({ href: `/categories/${category.slug}`, label: category.name })),
        ...(giftCardSlug ? [{ href: `/products/${giftCardSlug}`, label: 'Gift cards' }] : []),
        { href: '/seller/apply', label: 'Sell' },
        { href: '/account/business', label: 'Business' },
    ];

    function switchPreference(field: 'locale_code' | 'currency_code', value: string) {
        router.post('/preferences', { [field]: value, redirect_to: window.location.pathname + window.location.search });
    }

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

    return (
        <div
            data-theme={theme?.code || 'atelier'}
            data-headings={theme?.headings || 'serif'}
            style={themeStyle}
            className="min-h-screen bg-[var(--color-paper)] text-[var(--color-ink)]"
        >
            {theme?.preview && (
                <div className="bg-[var(--color-ink)] px-5 py-2 text-center text-xs tracking-wide text-white">
                    Theme preview: {theme.name} — only visible in your admin session. Clear it from Admin, Themes.
                </div>
            )}
            <div className="border-b border-[var(--color-line)] bg-[var(--color-sand)]/90 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-5 py-3 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase sm:px-8">
                    <p className="inline-flex items-center gap-1.5">
                        <Truck size={14} strokeWidth={1.7} className="text-[var(--color-moss)]" />
                        {theme?.announcement ||
                            (freeShippingOverCents != null
                                ? `Free shipping on orders over ${formatMoney(freeShippingOverCents, currency, exchangeRate)}`
                                : 'Shipping calculated at checkout')}
                    </p>
                    <p className="hidden sm:block">30-day returns</p>
                </div>
            </div>

            <header className="sticky top-0 z-30 border-b border-[var(--color-line)]/80 bg-[var(--color-paper)]/92 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center gap-3 px-5 py-4 sm:gap-6 sm:px-8">
                    <button
                        type="button"
                        aria-label={menuOpen ? 'Close menu' : 'Open menu'}
                        aria-expanded={menuOpen}
                        onClick={() => setMenuOpen(!menuOpen)}
                        className="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-full border border-[var(--color-line)] md:hidden"
                    >
                        {menuOpen ? <X size={18} strokeWidth={1.7} /> : <Menu size={18} strokeWidth={1.7} />}
                    </button>
                    <Link href="/" className="group flex shrink-0 items-baseline gap-2">
                        <span className="font-serif text-2xl tracking-tight text-[var(--color-ink)] sm:text-3xl">
                            {theme?.logoText || name}
                        </span>
                        <span className="hidden text-[10px] tracking-[0.28em] text-[var(--color-muted)] uppercase lg:inline">
                            marketplace
                        </span>
                    </Link>

                    <form onSubmit={submitSearch} role="search" className="hidden min-w-0 flex-1 md:block">
                        <label className="relative block">
                            <Search
                                size={16}
                                strokeWidth={1.7}
                                className="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-[var(--color-muted)]"
                            />
                            <input
                                type="search"
                                value={searchQuery}
                                onChange={(e) => setSearchQuery(e.target.value)}
                                placeholder="Search products"
                                aria-label="Search products"
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-surface py-2.5 pr-4 pl-11 text-sm placeholder:text-[var(--color-muted)] focus:border-[var(--color-moss)]"
                            />
                        </label>
                    </form>

                    <div className="ml-auto flex shrink-0 items-center gap-3">
                        {locales.length > 1 && (
                            <select
                                aria-label="Language"
                                value={locale}
                                onChange={(e) => switchPreference('locale_code', e.target.value)}
                                className="hidden rounded-[2px] border border-[var(--color-line)] bg-transparent px-2 py-1.5 text-xs text-[var(--color-muted)] md:block"
                            >
                                {locales.map((option) => (
                                    <option key={option.code} value={option.code}>
                                        {option.name}
                                    </option>
                                ))}
                            </select>
                        )}
                        {currencies.length > 1 && (
                            <select
                                aria-label="Currency"
                                value={currency}
                                onChange={(e) => switchPreference('currency_code', e.target.value)}
                                className="hidden rounded-[2px] border border-[var(--color-line)] bg-transparent px-2 py-1.5 text-xs text-[var(--color-muted)] md:block"
                            >
                                {currencies.map((option) => (
                                    <option key={option.code} value={option.code}>
                                        {option.code}
                                    </option>
                                ))}
                            </select>
                        )}
                        <Link
                            href="/account"
                            className="hidden items-center gap-1.5 text-sm text-[var(--color-muted)] transition hover:text-[var(--color-ink)] sm:inline-flex"
                        >
                            <UserRound size={15} strokeWidth={1.7} />
                            Account
                        </Link>
                        {compareCount > 0 && (
                            <Link
                                href="/compare"
                                className="hidden items-center gap-1.5 text-sm text-[var(--color-muted)] transition hover:text-[var(--color-ink)] lg:inline-flex"
                            >
                                <Scale size={15} strokeWidth={1.7} />
                                Compare ({compareCount})
                            </Link>
                        )}
                        <Link
                            href="/cart"
                            className="inline-flex items-center gap-2 rounded-full border border-[var(--color-line)] px-4 py-2 text-sm transition hover:border-[var(--color-ink)] hover:bg-surface"
                        >
                            <ShoppingBag size={15} strokeWidth={1.7} />
                            <span>Cart</span>
                            <span className="inline-flex min-w-5 items-center justify-center rounded-full bg-[var(--color-moss)] px-1.5 py-0.5 text-[10px] font-medium text-white">
                                {cart.count}
                            </span>
                        </Link>
                    </div>
                </div>

                <nav
                    aria-label="Categories"
                    className="mx-auto hidden max-w-7xl items-center gap-7 overflow-x-auto px-5 pb-3 text-sm whitespace-nowrap text-[var(--color-muted)] sm:px-8 md:flex"
                >
                    {discoveryLinks.map((link) => (
                        <Link
                            key={link.href + link.label}
                            href={link.href}
                            className="transition hover:text-[var(--color-ink)]"
                        >
                            {link.label}
                        </Link>
                    ))}
                    <span className="ml-auto flex gap-7">
                        <Link href="/about" className="transition hover:text-[var(--color-ink)]">
                            About
                        </Link>
                        <Link href="/contact" className="transition hover:text-[var(--color-ink)]">
                            Contact
                        </Link>
                    </span>
                </nav>

                {menuOpen && (
                    <div className="max-h-[calc(100dvh-140px)] overflow-y-auto border-t border-[var(--color-line)] px-5 py-4 md:hidden">
                        <form onSubmit={submitSearch} role="search">
                            <label className="relative block">
                                <Search
                                    size={16}
                                    strokeWidth={1.7}
                                    className="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-[var(--color-muted)]"
                                />
                                <input
                                    type="search"
                                    value={searchQuery}
                                    onChange={(e) => setSearchQuery(e.target.value)}
                                    placeholder="Search products"
                                    aria-label="Search products"
                                    className="w-full rounded-[2px] border border-[var(--color-line)] bg-surface py-2.5 pr-4 pl-11 text-sm placeholder:text-[var(--color-muted)] focus:border-[var(--color-moss)]"
                                />
                            </label>
                        </form>
                        <nav aria-label="Menu" className="mt-2 divide-y divide-[var(--color-line)]">
                            {[
                                ...discoveryLinks,
                                { href: '/account', label: 'Account' },
                                ...(compareCount > 0 ? [{ href: '/compare', label: `Compare (${compareCount})` }] : []),
                                { href: '/about', label: 'About' },
                                { href: '/contact', label: 'Contact' },
                            ].map((link) => (
                                <Link
                                    key={link.href + link.label}
                                    href={link.href}
                                    onClick={() => setMenuOpen(false)}
                                    className="flex min-h-11 items-center py-2 text-[15px]"
                                >
                                    {link.label}
                                </Link>
                            ))}
                        </nav>
                        {(locales.length > 1 || currencies.length > 1) && (
                            <div className="mt-4 flex gap-3">
                                {locales.length > 1 && (
                                    <select
                                        aria-label="Language"
                                        value={locale}
                                        onChange={(e) => switchPreference('locale_code', e.target.value)}
                                        className="min-h-11 flex-1 rounded-[2px] border border-[var(--color-line)] bg-transparent px-3 text-sm text-[var(--color-muted)]"
                                    >
                                        {locales.map((option) => (
                                            <option key={option.code} value={option.code}>
                                                {option.name}
                                            </option>
                                        ))}
                                    </select>
                                )}
                                {currencies.length > 1 && (
                                    <select
                                        aria-label="Currency"
                                        value={currency}
                                        onChange={(e) => switchPreference('currency_code', e.target.value)}
                                        className="min-h-11 flex-1 rounded-[2px] border border-[var(--color-line)] bg-transparent px-3 text-sm text-[var(--color-muted)]"
                                    >
                                        {currencies.map((option) => (
                                            <option key={option.code} value={option.code}>
                                                {option.code}
                                            </option>
                                        ))}
                                    </select>
                                )}
                            </div>
                        )}
                    </div>
                )}
            </header>

            {status && (
                <div className="border-b border-success-line bg-success-soft">
                    <div className="mx-auto max-w-7xl px-5 py-3 text-sm text-success sm:px-8">{status}</div>
                </div>
            )}

            <main>{children}</main>
            <InstallPrompt />

            {!cookieConsent?.set && (
                <div className="fixed inset-x-0 bottom-0 z-40 border-t border-[var(--color-line)] bg-surface/97 shadow-[0_-8px_30px_rgba(0,0,0,0.08)]">
                    <div className="mx-auto flex max-w-7xl flex-col gap-2 px-5 py-3 sm:flex-row sm:flex-wrap sm:items-center sm:gap-x-4 sm:px-8">
                        <p className="min-w-0 text-[13px] leading-5 text-[var(--color-muted)] sm:flex-1">
                            <span className="font-medium text-[var(--color-ink)]">Cookies.</span> Essential cookies keep
                            your cart and sign-in working; analytics and marketing are optional.
                        </p>
                        {customizing && (
                            <div className="flex w-full flex-wrap gap-5 text-sm sm:w-auto">
                                <label className="flex items-center gap-2">
                                    <input type="checkbox" checked disabled /> Essential (always on)
                                </label>
                                <label className="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        checked={analytics}
                                        onChange={(e) => setAnalytics(e.target.checked)}
                                    />{' '}
                                    Analytics
                                </label>
                                <label className="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        checked={marketing}
                                        onChange={(e) => setMarketing(e.target.checked)}
                                    />{' '}
                                    Marketing
                                </label>
                            </div>
                        )}
                        <div className="flex shrink-0 gap-2">
                            {customizing ? (
                                <button
                                    type="button"
                                    onClick={() => saveConsent(analytics, marketing)}
                                    className="min-h-10 rounded-[2px] bg-[var(--color-ink)] px-3.5 text-[13px] text-white"
                                >
                                    Save choices
                                </button>
                            ) : (
                                <button
                                    type="button"
                                    onClick={() => setCustomizing(true)}
                                    className="min-h-10 rounded-[2px] border border-[var(--color-line)] px-3.5 text-[13px]"
                                >
                                    Customize
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={() => saveConsent(false, false)}
                                className="min-h-10 rounded-[2px] border border-[var(--color-line)] px-3.5 text-[13px]"
                            >
                                Reject
                            </button>
                            <button
                                type="button"
                                onClick={() => saveConsent(true, true)}
                                className="min-h-10 rounded-[2px] bg-[var(--color-ink)] px-3.5 text-[13px] text-white"
                            >
                                Accept all
                            </button>
                        </div>
                    </div>
                </div>
            )}

            <footer className="mt-20 border-t border-[var(--color-line)] bg-sand">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-14 sm:px-8 md:grid-cols-4">
                    <div className="md:col-span-2">
                        <p className="font-serif text-3xl tracking-tight">{name}</p>
                        <p className="mt-4 max-w-md text-sm leading-7 text-[var(--color-muted)]">
                            A modern commerce experience built on Laravel Rust. Fast by nature, designed with care, and
                            ready for real storefronts.
                        </p>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">Shop</p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <Link href="/products" className="hover:text-[var(--color-ink)]">
                                    All products
                                </Link>
                            </li>
                            <li>
                                <Link href="/cart" className="hover:text-[var(--color-ink)]">
                                    Cart
                                </Link>
                            </li>
                            <li>
                                <Link href="/checkout" className="hover:text-[var(--color-ink)]">
                                    Checkout
                                </Link>
                            </li>
                        </ul>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                            Company
                        </p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <Link href="/about" className="hover:text-[var(--color-ink)]">
                                    About
                                </Link>
                            </li>
                            <li>
                                <Link href="/contact" className="hover:text-[var(--color-ink)]">
                                    Contact
                                </Link>
                            </li>
                            <li>
                                <Link href="/seller/apply" className="hover:text-[var(--color-ink)]">
                                    Sell on Rupirate
                                </Link>
                            </li>
                            <li>
                                <Link href="/shipping-returns" className="hover:text-[var(--color-ink)]">
                                    Shipping &amp; returns
                                </Link>
                            </li>
                            {(footerPages ?? []).map((page) => (
                                <li key={page.slug}>
                                    <Link href={`/pages/${page.slug}`} className="hover:text-[var(--color-ink)]">
                                        {page.title}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                        <p className="mt-8 text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                            Newsletter
                        </p>
                        <form
                            className="mt-4 flex max-w-xs gap-2"
                            onSubmit={(e) => {
                                e.preventDefault();
                                router.post('/newsletter/subscribe', {
                                    email: newsletterEmail,
                                    source: 'footer',
                                    redirect_to: window.location.pathname + window.location.search,
                                });
                                setNewsletterEmail('');
                            }}
                        >
                            <input
                                type="email"
                                required
                                value={newsletterEmail}
                                onChange={(e) => setNewsletterEmail(e.target.value)}
                                placeholder="Email address"
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2 text-sm focus:border-[var(--color-moss)]"
                            />
                            <button className="shrink-0 rounded-full bg-[var(--color-moss)] px-4 py-2 text-sm font-medium text-white">
                                Join
                            </button>
                        </form>
                        <p className="mt-2 text-xs text-[var(--color-muted)]">
                            We email a confirmation link first — no spam.
                        </p>
                    </div>
                </div>
                <div className="border-t border-[var(--color-line)] px-5 py-5 text-center text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase sm:px-8">
                    © {new Date().getFullYear()} {name}. All rights reserved.
                </div>
            </footer>
        </div>
    );
}
