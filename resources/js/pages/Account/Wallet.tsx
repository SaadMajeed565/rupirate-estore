import { Head } from '@inertiajs/react';
import AccountTabs from '../../components/AccountTabs';
import AccountLayout from '../../layouts/AccountLayout';
import { BookingsSection } from './Bookings';
import { DownloadsSection } from './Downloads';
import { GiftCardsSection } from './GiftCards';
import { LoyaltySection } from './Loyalty';
import { SubscriptionsSection } from './Subscriptions';

type Props = {
    tab: string;
    visibleTabs: string[];
    account: { name: string; email: string; role: string };
    loyaltyAccount: React.ComponentProps<typeof LoyaltySection>['account'];
    loyaltySettings: React.ComponentProps<typeof LoyaltySection>['settings'];
    loyaltyTransactions: React.ComponentProps<typeof LoyaltySection>['transactions'];
    giftCards: React.ComponentProps<typeof GiftCardsSection>['giftCards'];
    checkedCard?: React.ComponentProps<typeof GiftCardsSection>['checkedCard'];
    downloads: React.ComponentProps<typeof DownloadsSection>['downloads'];
    bookings: React.ComponentProps<typeof BookingsSection>['bookings'];
    subscriptions: React.ComponentProps<typeof SubscriptionsSection>['subscriptions'];
};

export default function AccountWallet(props: Props) {
    const { tab, visibleTabs } = props;
    const allTabs = [
        { key: 'loyalty', label: 'Loyalty points', href: '/account/wallet?tab=loyalty' },
        {
            key: 'gift-cards',
            label: 'Gift cards',
            href: '/account/wallet?tab=gift-cards',
            count: props.giftCards.length,
        },
        { key: 'downloads', label: 'Downloads', href: '/account/wallet?tab=downloads', count: props.downloads.length },
        { key: 'bookings', label: 'Bookings', href: '/account/wallet?tab=bookings', count: props.bookings.length },
        {
            key: 'subscriptions',
            label: 'Subscriptions',
            href: '/account/wallet?tab=subscriptions',
            count: props.subscriptions.length,
        },
    ];
    const tabs = allTabs.filter((item) => visibleTabs.includes(item.key));
    return (
        <AccountLayout title="Wallet & perks" active="wallet">
            <Head title="Wallet & perks" />
            <AccountTabs tabs={tabs} active={tab} />
            {tab === 'gift-cards' ? (
                <GiftCardsSection giftCards={props.giftCards} checkedCard={props.checkedCard} />
            ) : tab === 'downloads' ? (
                <DownloadsSection account={props.account} downloads={props.downloads} />
            ) : tab === 'bookings' ? (
                <BookingsSection bookings={props.bookings} />
            ) : tab === 'subscriptions' ? (
                <SubscriptionsSection subscriptions={props.subscriptions} />
            ) : (
                <LoyaltySection
                    account={props.loyaltyAccount}
                    settings={props.loyaltySettings}
                    transactions={props.loyaltyTransactions}
                />
            )}
        </AccountLayout>
    );
}
