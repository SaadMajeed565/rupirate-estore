import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { campaignsResource } from '../../../../components/admin/marketingResources';
import type { Paginator, NewsletterCampaign } from '../../../../types';

export default function Index({
    campaigns,
    subscriberCount,
}: {
    campaigns: Paginator<NewsletterCampaign>;
    subscriberCount: number;
}) {
    return (
        <MarketingIndex
            resource={campaignsResource}
            paginator={campaigns}
            intro={
                <p className="mb-4 text-sm text-[var(--color-muted)]">
                    {subscriberCount} subscribed {subscriberCount === 1 ? 'address' : 'addresses'} will receive a
                    campaign sent now.
                </p>
            }
        />
    );
}
