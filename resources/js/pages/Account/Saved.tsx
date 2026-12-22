import { Head } from '@inertiajs/react';
import AccountTabs from '../../components/AccountTabs';
import AccountLayout from '../../layouts/AccountLayout';
import { CompareSection } from '../Products/Compare';
import { WishlistSection } from './Wishlist';

type Props = {
    tab: string;
    account: { name: string; email: string; role: string };
    wishlistItems: React.ComponentProps<typeof WishlistSection>['items'];
    compareEntries: React.ComponentProps<typeof CompareSection>['entries'];
    attributeRows: React.ComponentProps<typeof CompareSection>['attributeRows'];
};

export default function AccountSaved({ tab, account, wishlistItems, compareEntries, attributeRows }: Props) {
    const tabs = [
        { key: 'wishlist', label: 'Wishlist', href: '/account/saved?tab=wishlist', count: wishlistItems.length },
        { key: 'compare', label: 'Compare', href: '/account/saved?tab=compare', count: compareEntries.length },
    ];
    return (
        <AccountLayout title="Saved" active="saved">
            <Head title="Saved" />
            <AccountTabs tabs={tabs} active={tab} />
            {tab === 'compare' ? (
                <CompareSection entries={compareEntries} attributeRows={attributeRows} />
            ) : (
                <WishlistSection account={account} items={wishlistItems} />
            )}
        </AccountLayout>
    );
}
