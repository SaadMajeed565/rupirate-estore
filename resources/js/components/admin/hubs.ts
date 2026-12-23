import type { AdminTab } from './AdminTabs';

/**
 * The merged admin hubs. One nav item per hub; each tab is the old
 * page, served by its original handler at a `?tab=` URL. Old page
 * URLs redirect to their tab (see `admin::hubs`).
 */
export const catalogStructureTabs: AdminTab[] = [
    { key: 'attributes', label: 'Attributes', href: '/admin/catalog-structure?tab=attributes' },
    { key: 'families', label: 'Attribute families', href: '/admin/catalog-structure?tab=families' },
];

export const shippingTabs: AdminTab[] = [
    { key: 'methods', label: 'Methods', href: '/admin/shipping?tab=methods' },
    { key: 'zones', label: 'Zones', href: '/admin/shipping?tab=zones' },
];

export const marketsTabs: AdminTab[] = [
    { key: 'channels', label: 'Channels', href: '/admin/markets?tab=channels' },
    { key: 'locales', label: 'Locales', href: '/admin/markets?tab=locales' },
    { key: 'currencies', label: 'Currencies', href: '/admin/markets?tab=currencies' },
];

export const contentTabs: AdminTab[] = [
    { key: 'pages', label: 'CMS pages', href: '/admin/content?tab=pages' },
    { key: 'blocks', label: 'CMS blocks', href: '/admin/content?tab=blocks' },
    { key: 'banners', label: 'Banners', href: '/admin/content?tab=banners' },
    { key: 'themes', label: 'Themes', href: '/admin/content?tab=themes' },
];

export const emailTabs: AdminTab[] = [
    { key: 'audience', label: 'Audience', href: '/admin/email?tab=audience' },
    { key: 'campaigns', label: 'Campaigns', href: '/admin/email?tab=campaigns' },
];

export const searchSeoTabs: AdminTab[] = [
    { key: 'search', label: 'Search terms & synonyms', href: '/admin/search-seo?tab=search' },
    { key: 'rewrites', label: 'URL rewrites', href: '/admin/search-seo?tab=rewrites' },
];

export const promotionsTabs: AdminTab[] = [
    { key: 'coupons', label: 'Coupons', href: '/admin/promotions?tab=coupons' },
    { key: 'rules', label: 'Price rules', href: '/admin/promotions?tab=rules' },
    { key: 'tier-prices', label: 'Tier prices', href: '/admin/promotions?tab=tier-prices' },
];

export const customersTabs: AdminTab[] = [
    { key: 'customers', label: 'Customers', href: '/admin/customers?tab=customers' },
    {
        key: 'deletion-requests',
        label: 'Deletion requests',
        href: '/admin/customers?tab=deletion-requests',
        badgeKey: 'deletion-requests',
    },
];

export const developersTabs: AdminTab[] = [
    { key: 'tokens', label: 'API tokens', href: '/admin/developers?tab=tokens' },
    { key: 'webhooks', label: 'Webhooks', href: '/admin/developers?tab=webhooks' },
    { key: 'docs', label: 'API reference', href: '/admin/developers?tab=docs' },
];

/**
 * Split pages (Group 4): marketplace sub-pages and the
 * operations-vs-settings tabs. Same AdminTabs bar; marketplace
 * hrefs are real sub-page routes, the rest are `?tab=` URLs served
 * by the original handler.
 */
export const marketplaceTabs: AdminTab[] = [
    { key: 'sellers', label: 'Sellers', href: '/admin/marketplace/sellers', badgeKey: 'marketplace-sellers' },
    {
        key: 'approvals',
        label: 'Product approvals',
        href: '/admin/marketplace/approvals',
        badgeKey: 'marketplace-approvals',
    },
    { key: 'payouts', label: 'Payouts', href: '/admin/marketplace/payouts', badgeKey: 'marketplace-payouts' },
    { key: 'settings', label: 'Settings', href: '/admin/marketplace/settings' },
];

export const inventoryTabs: AdminTab[] = [
    { key: 'stock', label: 'Stock', href: '/admin/inventory?tab=stock', badgeKey: 'inventory' },
    { key: 'sources', label: 'Sources', href: '/admin/inventory?tab=sources' },
    { key: 'movements', label: 'Movements', href: '/admin/inventory?tab=movements' },
];

export const loyaltyTabs: AdminTab[] = [
    { key: 'balances', label: 'Balances & activity', href: '/admin/loyalty?tab=balances' },
    { key: 'settings', label: 'Settings', href: '/admin/loyalty?tab=settings' },
];

export const bookingsTabs: AdminTab[] = [
    { key: 'calendar', label: 'Calendar', href: '/admin/bookings?tab=calendar' },
    { key: 'schedules', label: 'Schedules & blackouts', href: '/admin/bookings?tab=schedules' },
];

export const subscriptionsTabs: AdminTab[] = [
    { key: 'subscribers', label: 'Subscribers', href: '/admin/subscriptions?tab=subscribers' },
    { key: 'plans', label: 'Plans', href: '/admin/subscriptions?tab=plans' },
];

export const opsTabs: AdminTab[] = [
    { key: 'health', label: 'Health & queues', href: '/admin/ops?tab=health' },
    { key: 'backups', label: 'Backups', href: '/admin/ops?tab=backups' },
];
