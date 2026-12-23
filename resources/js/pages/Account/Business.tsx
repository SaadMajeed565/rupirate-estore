import { Head } from '@inertiajs/react';
import AccountTabs from '../../components/AccountTabs';
import AccountLayout from '../../layouts/AccountLayout';
import { CompanyCreditSection, CompanyTeamSection } from './Company';
import type { CompanyData } from './Company';
import { QuotesSection } from './Quotes';

type Props = {
    tab: string;
    account: { name: string; email: string; role: string };
    companyData: CompanyData;
    quotes: React.ComponentProps<typeof QuotesSection>['quotes'];
    creditAvailableCents?: number | null;
};

export default function AccountBusiness({ tab, companyData, quotes, creditAvailableCents }: Props) {
    const tabs = [
        { key: 'team', label: 'Team & approvals', href: '/account/business?tab=team' },
        { key: 'quotes', label: 'Quotes', href: '/account/business?tab=quotes', count: quotes.length },
        ...(companyData.company
            ? [
                  {
                      key: 'credit',
                      label: 'Credit',
                      href: '/account/business?tab=credit',
                      count: companyData.credit_orders.length,
                  },
              ]
            : []),
    ];
    return (
        <AccountLayout title="Business" active="business">
            <Head title="Business" />
            <AccountTabs tabs={tabs} active={tab} />
            {tab === 'quotes' ? (
                <QuotesSection quotes={quotes} creditAvailableCents={creditAvailableCents} />
            ) : tab === 'credit' ? (
                <CompanyCreditSection data={companyData} />
            ) : (
                <CompanyTeamSection data={companyData} />
            )}
        </AccountLayout>
    );
}
