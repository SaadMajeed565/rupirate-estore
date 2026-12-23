import { router } from '@inertiajs/react';
import { formatMoney } from '../../lib/money';
import { ActiveBadge } from './MarketingCrud';
import type { MarketingResource } from './MarketingCrud';
import StatusBadge from './StatusBadge';
import { contentTabs, emailTabs, promotionsTabs, searchSeoTabs } from './hubs';

const channelField = {
    name: 'channel_id',
    label: 'Channel',
    lookup: 'channels' as const,
    hint: 'Leave as Any to show on every channel.',
};
const localeField = {
    name: 'locale_code',
    label: 'Locale',
    lookup: 'locales' as const,
    lookupValue: 'code' as const,
    hint: 'Leave as Any to show in every locale. A locale-specific version wins over the generic one.',
};
const activeField = { name: 'is_active', label: 'Active', type: 'checkbox' as const, defaultValue: true };
const positionField = {
    name: 'position',
    label: 'Position',
    type: 'number' as const,
    hint: 'Lower numbers show first.',
};

export const rulesResource: MarketingResource = {
    title: 'Price rules',
    singular: 'price rule',
    active: 'marketing-rules',
    hub: { title: 'Promotions & pricing', active: 'promotions', tab: 'rules', tabs: promotionsTabs },
    basePath: '/admin/marketing/rules',
    description:
        'Stacking order: group price, then catalog rules on the unit price, then cart rules, then a coupon on what remains. Lower priority runs first.',
    fields: [
        { name: 'name', label: 'Name', required: true, wide: true },
        {
            name: 'kind',
            label: 'Rule type',
            type: 'select',
            required: true,
            defaultValue: 'cart',
            options: [
                { value: 'catalog', label: 'Catalog (unit price)' },
                { value: 'cart', label: 'Cart' },
            ],
        },
        {
            name: 'action_kind',
            label: 'Action',
            type: 'select',
            required: true,
            defaultValue: 'percent_cart',
            options: [
                { value: 'percent_item', label: 'Percent off item' },
                { value: 'fixed_item', label: 'Fixed amount off item (cents)' },
                { value: 'percent_cart', label: 'Percent off cart' },
                { value: 'fixed_cart', label: 'Fixed amount off cart (cents)' },
                { value: 'free_shipping', label: 'Free shipping' },
                { value: 'buy_x_get_y', label: 'Buy X get Y free' },
            ],
            hint: 'Catalog rules only support the two item actions.',
        },
        { name: 'action_value', label: 'Value (percent 1–100, or cents)', type: 'number' },
        { name: 'category_id', label: 'Category condition', lookup: 'categories' },
        { name: 'product_id', label: 'Product condition', lookup: 'products' },
        { name: 'customer_group_id', label: 'Customer group condition', lookup: 'customerGroups' },
        {
            name: 'min_subtotal_cents',
            label: 'Minimum cart subtotal (cents)',
            type: 'number',
            hint: 'Cart rules only.',
        },
        { name: 'min_quantity', label: 'Minimum quantity', type: 'number' },
        { name: 'buy_quantity', label: 'Buy quantity (buy-X-get-Y)', type: 'number' },
        { name: 'get_quantity', label: 'Get quantity (buy-X-get-Y)', type: 'number' },
        {
            name: 'get_product_id',
            label: 'Free product (buy-X-get-Y)',
            lookup: 'products',
            hint: 'Leave as Any to make the cheapest matching items free.',
        },
        { name: 'priority', label: 'Priority', type: 'number', hint: 'Lower runs first.' },
        { name: 'starts_at', label: 'Starts at', type: 'datetime' },
        { name: 'ends_at', label: 'Ends at', type: 'datetime' },
        { name: 'description', label: 'Description', type: 'textarea' },
        { name: 'stop_processing', label: 'Stop processing further rules after this one applies', type: 'checkbox' },
        activeField,
    ],
    columns: [
        { label: 'Name', render: (row) => row.name },
        { label: 'Type', render: (row) => <span className="capitalize">{row.kind}</span> },
        {
            label: 'Action',
            render: (row) =>
                row.action_kind === 'free_shipping'
                    ? 'Free shipping'
                    : row.action_kind === 'buy_x_get_y'
                      ? `Buy ${row.buy_quantity} get ${row.get_quantity}`
                      : row.action_kind.startsWith('percent')
                        ? `${row.action_value}% off`
                        : `${formatMoney(row.action_value)} off`,
        },
        { label: 'Priority', render: (row) => row.priority },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.name,
};

export const pagesResource: MarketingResource = {
    title: 'CMS pages',
    singular: 'page',
    active: 'marketing-pages',
    hub: { title: 'Content & appearance', active: 'content', tab: 'pages', tabs: contentTabs },
    basePath: '/admin/marketing/pages',
    description:
        'Pages render at /pages/{slug}. A page with slug "about", "contact" or "shipping-returns" replaces the built-in copy.',
    fields: [
        { name: 'title', label: 'Title', required: true },
        { name: 'slug', label: 'Slug', hint: 'Leave empty to generate it from the title.' },
        { name: 'lead', label: 'Lead', wide: true },
        { name: 'body', label: 'Content', type: 'textarea', required: true },
        { name: 'meta_title', label: 'SEO title' },
        { name: 'meta_keywords', label: 'SEO keywords' },
        { name: 'meta_description', label: 'SEO description', type: 'textarea' },
        channelField,
        localeField,
        positionField,
        { name: 'show_in_footer', label: 'Show in footer', type: 'checkbox' },
        activeField,
    ],
    columns: [
        { label: 'Title', render: (row) => row.title },
        { label: 'Slug', render: (row) => <span className="font-mono text-xs">/pages/{row.slug}</span> },
        { label: 'Footer', render: (row) => (row.show_in_footer ? 'Yes' : '—') },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.title,
};

export const blocksResource: MarketingResource = {
    title: 'CMS blocks',
    singular: 'block',
    active: 'marketing-blocks',
    hub: { title: 'Content & appearance', active: 'content', tab: 'blocks', tabs: contentTabs },
    basePath: '/admin/marketing/blocks',
    description: 'Static content blocks shown on the homepage.',
    fields: [
        { name: 'title', label: 'Title', required: true },
        { name: 'code', label: 'Code', required: true, hint: 'A short identifier, e.g. home-promo.' },
        { name: 'content', label: 'Content', type: 'textarea', required: true },
        channelField,
        localeField,
        positionField,
        activeField,
    ],
    columns: [
        { label: 'Title', render: (row) => row.title },
        { label: 'Code', render: (row) => <span className="font-mono text-xs">{row.code}</span> },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.title,
};

export const bannersResource: MarketingResource = {
    title: 'Banners',
    singular: 'banner',
    active: 'marketing-banners',
    hub: { title: 'Content & appearance', active: 'content', tab: 'banners', tabs: contentTabs },
    basePath: '/admin/marketing/banners',
    description: 'Homepage banners, shown in position order while inside their schedule.',
    fields: [
        { name: 'title', label: 'Title', required: true },
        { name: 'subtitle', label: 'Subtitle' },
        { name: 'image_url', label: 'Image URL', wide: true },
        { name: 'link_url', label: 'Link URL' },
        { name: 'button_text', label: 'Button text' },
        channelField,
        localeField,
        { name: 'starts_at', label: 'Starts at', type: 'datetime' },
        { name: 'ends_at', label: 'Ends at', type: 'datetime' },
        positionField,
        activeField,
    ],
    columns: [
        { label: 'Title', render: (row) => row.title },
        { label: 'Position', render: (row) => row.position },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.title,
};

export const subscribersResource: MarketingResource = {
    title: 'Newsletter subscribers',
    singular: 'subscriber',
    active: 'marketing-subscribers',
    hub: { title: 'Email', active: 'email', tab: 'audience', tabs: emailTabs },
    basePath: '/admin/marketing/subscribers',
    description: 'Storefront signups confirm by email (double opt-in) before any campaign is sent to them.',
    fields: [
        { name: 'email', label: 'Email', required: true },
        { name: 'name', label: 'Name' },
        {
            name: 'status',
            label: 'Status',
            type: 'select',
            required: true,
            defaultValue: 'subscribed',
            options: [
                { value: 'pending', label: 'Pending confirmation' },
                { value: 'subscribed', label: 'Subscribed' },
                { value: 'unsubscribed', label: 'Unsubscribed' },
            ],
        },
        { name: 'source', label: 'Source' },
    ],
    columns: [
        { label: 'Email', render: (row) => row.email },
        { label: 'Name', render: (row) => row.name ?? '—' },
        {
            label: 'Status',
            render: (row) => (
                <StatusBadge tone={row.status === 'subscribed' ? 'moss' : row.status === 'pending' ? 'amber' : 'slate'}>
                    {row.status}
                </StatusBadge>
            ),
        },
        { label: 'Source', render: (row) => row.source ?? '—' },
    ],
    rowLabel: (row) => row.email,
};

export const campaignsResource: MarketingResource = {
    title: 'Newsletter campaigns',
    singular: 'campaign',
    active: 'marketing-campaigns',
    hub: { title: 'Email', active: 'email', tab: 'campaigns', tabs: emailTabs },
    basePath: '/admin/marketing/campaigns',
    description: 'Campaigns send through the queue to subscribed addresses, with open and click tracking per delivery.',
    fields: [
        { name: 'subject', label: 'Subject', required: true, wide: true },
        { name: 'body', label: 'Body', type: 'textarea', required: true },
        {
            name: 'scheduled_at',
            label: 'Schedule for',
            type: 'datetime',
            hint: 'Leave empty to keep as a draft and send manually.',
        },
    ],
    columns: [
        { label: 'Subject', render: (row) => row.subject },
        {
            label: 'Status',
            render: (row) => (
                <StatusBadge tone={row.status === 'sent' ? 'moss' : row.status === 'draft' ? 'slate' : 'amber'}>
                    {row.status}
                </StatusBadge>
            ),
        },
        { label: 'Recipients', render: (row) => row.recipient_count },
        { label: 'Opens', render: (row) => row.open_count },
        { label: 'Clicks', render: (row) => row.click_count },
    ],
    rowLabel: (row) => row.subject,
    extraActions: (row) =>
        row.status === 'draft' || row.status === 'queued' ? (
            <button
                type="button"
                onClick={() => {
                    if (confirm(`Send "${row.subject}" to all subscribers now?`)) {
                        router.post(`/admin/marketing/campaigns/${row.id}/send`, {}, { preserveScroll: true });
                    }
                }}
                className="font-medium text-[var(--color-moss)] hover:underline"
            >
                Send now
            </button>
        ) : null,
};

export const synonymsResource: MarketingResource = {
    title: 'Search synonyms',
    singular: 'synonym',
    active: 'marketing-search',
    hub: { title: 'Search & SEO', active: 'search-seo', tab: 'search', tabs: searchSeoTabs },
    basePath: '/admin/marketing/search',
    description: 'Expand a search term with synonyms, or redirect it straight to a page.',
    fields: [
        { name: 'term', label: 'Search term', required: true },
        { name: 'synonyms', label: 'Synonyms', hint: 'Comma separated, e.g. sneakers, trainers.' },
        {
            name: 'redirect_url',
            label: 'Redirect URL',
            wide: true,
            hint: 'Optional. When set, searching this term goes straight there.',
        },
        activeField,
    ],
    columns: [
        { label: 'Term', render: (row) => row.term },
        { label: 'Synonyms', render: (row) => row.synonyms ?? '—' },
        { label: 'Redirect', render: (row) => row.redirect_url ?? '—' },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.term,
};

export const rewritesResource: MarketingResource = {
    title: 'URL rewrites',
    singular: 'rewrite',
    active: 'marketing-rewrites',
    hub: { title: 'Search & SEO', active: 'search-seo', tab: 'rewrites', tabs: searchSeoTabs },
    basePath: '/admin/marketing/rewrites',
    description:
        'Redirects apply when the source path would otherwise 404, so they never shadow a live page. Product and category slug changes add their own history automatically.',
    fields: [
        { name: 'source_path', label: 'Source path', required: true, hint: 'e.g. /old-page' },
        { name: 'target_path', label: 'Target path or URL', required: true, hint: 'e.g. /pages/about' },
        {
            name: 'status_code',
            label: 'Redirect type',
            type: 'select',
            required: true,
            defaultValue: 301,
            options: [
                { value: '301', label: '301 — permanent' },
                { value: '302', label: '302 — temporary' },
            ],
        },
        activeField,
    ],
    columns: [
        { label: 'Source', render: (row) => <span className="font-mono text-xs">{row.source_path}</span> },
        { label: 'Target', render: (row) => <span className="font-mono text-xs">{row.target_path}</span> },
        { label: 'Type', render: (row) => row.status_code },
        { label: 'Hits', render: (row) => row.hits },
        { label: 'Status', render: (row) => <ActiveBadge active={row.is_active} /> },
    ],
    rowLabel: (row) => row.source_path,
};
