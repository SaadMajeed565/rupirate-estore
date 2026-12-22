import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { campaignsResource } from '../../../../components/admin/marketingResources';
import type { NewsletterCampaign } from '../../../../types';

export default function Edit({ campaign }: { campaign: NewsletterCampaign }) {
    return <MarketingForm resource={campaignsResource} record={campaign} />;
}
