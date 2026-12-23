import { Head } from '@inertiajs/react';
import AccountTabs from '../../components/AccountTabs';
import AccountLayout from '../../layouts/AccountLayout';
import { PrivacySection } from './Privacy';
import { ProfileSection } from './Profile';
import { SecuritySection } from './Security';

type Props = {
    tab: string;
    account: { name: string; email: string; role: string; phone?: string | null };
    address?: React.ComponentProps<typeof ProfileSection>['address'];
    twoFactor: React.ComponentProps<typeof SecuritySection>['twoFactor'];
    enrollment: React.ComponentProps<typeof SecuritySection>['enrollment'];
    deletionRequest: React.ComponentProps<typeof PrivacySection>['deletionRequest'];
    cookieConsent: React.ComponentProps<typeof PrivacySection>['cookieConsent'];
};

const tabs = [
    { key: 'profile', label: 'Profile', href: '/account/settings?tab=profile' },
    { key: 'security', label: 'Security', href: '/account/settings?tab=security' },
    { key: 'privacy', label: 'Privacy', href: '/account/settings?tab=privacy' },
];

export default function AccountSettings({
    tab,
    account,
    address,
    twoFactor,
    enrollment,
    deletionRequest,
    cookieConsent,
}: Props) {
    return (
        <AccountLayout title="Settings" active="settings">
            <Head title="Settings" />
            <AccountTabs tabs={tabs} active={tab} />
            {tab === 'security' ? (
                <SecuritySection account={account} twoFactor={twoFactor} enrollment={enrollment} />
            ) : tab === 'privacy' ? (
                <PrivacySection account={account} deletionRequest={deletionRequest} cookieConsent={cookieConsent} />
            ) : (
                <ProfileSection account={account} address={address} />
            )}
        </AccountLayout>
    );
}
