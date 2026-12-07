// ============================================================================
// Module:       stories::drawer_window (example)
// Description:  Navigation Drawer + mail inbox stories.
//               Drawer: foreground Area overlay (z-layer above content).
//               Layout: full-width content (mail list + viewer) always.
// ============================================================================

//! Navigation Drawer stories — email inbox demo.

#![doc(hidden)]

use crate::{
    DrawerItem, DrawerVariant, MaterialButton, MaterialDrawer, NavigationBadge, NavigationItem,
    NavigationRail,
};
use eframe::egui::{self, RichText, ScrollArea, Stroke, Ui, Window};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

// ---------------------------------------------------------------------------
// Mail data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MailFolder {
    Inbox,
    Sent,
    Favorites,
    Trash,
    Personal,
    Work,
}

fn folder_for(idx: usize) -> MailFolder {
    match idx {
        0 => MailFolder::Inbox,
        1 => MailFolder::Sent,
        2 => MailFolder::Favorites,
        3 => MailFolder::Trash,
        4 => MailFolder::Personal,
        _ => MailFolder::Work,
    }
}

fn folder_label(idx: usize) -> &'static str {
    match idx {
        0 => "Inbox",
        1 => "Sent",
        2 => "Favorites",
        3 => "Trash",
        4 => "Personal",
        _ => "Work",
    }
}

#[derive(Clone)]
struct Mail {
    from_name: &'static str,
    from_email: &'static str,
    subject: &'static str,
    body: &'static str,
    received: &'static str,
    folder: MailFolder,
    is_read: bool,
}

fn sample_mails() -> Vec<Mail> {
    let mut v = Vec::with_capacity(120);

    // ---- Inbox (20) --------------------------------------------------------
    let inbox: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("William Smith",    "williamsmith@example.com",  "Meeting Tomorrow",          "Hi,\n\nLet's have a meeting tomorrow to discuss the project. I've been reviewing the project details and have some ideas I'd like to share. It's crucial that we align on our next steps to ensure the project's success.\n\nPlease come prepared with any questions or insights you may have. Looking forward to our meeting!\n\nBest regards,\nWilliam",           "just now",   true),
        ("Alice Smith",      "alicesmith@example.com",    "Re: Project Update",         "Thank you for the project update. It looks great! I've gone through the report, and the progress is impressive. The team has done a fantastic job.\n\nI have a few minor suggestions that I'll include in the attached document. Let's discuss these during our next meeting. Keep up the excellent work!\n\nBest regards,\nAlice",                               "2 hours ago",  true),
        ("Bob Johnson",      "bobjohnson@example.com",    "Weekend Plans",              "Any plans for the weekend? I was thinking of going hiking in the nearby mountains. It's been a while since we had some outdoor fun.\n\nIf you're interested, let me know and we can plan the details. It'll be a great way to unwind and enjoy nature.\n\nLooking forward to your response!\n\nBest,\nBob",                                                     "1 day ago",    true),
        ("Emily Davis",      "emilydavis@example.com",    "Re: Question about Budget",  "I have a question about the budget for the upcoming project. It seems like there's a discrepancy in the allocation of resources.\n\nI've reviewed the budget report and identified a few areas where we might be able to optimize our spending without compromising the project's quality.\n\nLet's discuss this further in our next meeting.\n\nThanks,\nEmily",   "2 days ago",   false),
        ("Michael Wilson",   "michaelwilson@example.com", "Important Announcement",     "I have an important announcement to make during our team meeting. It pertains to a strategic shift in our approach to the upcoming product launch.\n\nWe've received valuable feedback from our beta testers, and I believe it's time to make some adjustments to better meet our customers' needs.\n\nPlease be prepared to share your insights.\n\nRegards,\nMichael", "3 days ago",  false),
        ("Sarah Brown",      "sarahbrown@example.com",    "Re: Feedback on Proposal",   "Thank you for your feedback on the proposal. It looks great! I'm pleased to hear that you found it promising. The team worked diligently to address all the key points you raised.\n\nI've attached the revised proposal for your review. Please let me know if you have any further comments or suggestions.\n\nBest regards,\nSarah",                        "5 days ago",   true),
        ("David Lee",        "davidlee@example.com",      "New Project Idea",           "I have an exciting new project idea to discuss with you. It involves expanding our services to target a niche market that has shown considerable growth in recent months.\n\nI've prepared a detailed proposal outlining the potential benefits and the strategy for execution. Let's set up a meeting to dive into the details.\n\nBest regards,\nDavid",        "8 days ago",   false),
        ("Olivia Wilson",    "oliviawilson@example.com",  "Vacation Plans",             "Let's plan our vacation for next month. I've been thinking of visiting a tropical paradise, and I've put together some destination options.\n\nI believe it's time for us to unwind and recharge. Please take a look at the options and let me know your preferences.\n\nExcited to hear your thoughts!\nOlivia",                                                "12 days ago",  true),
        ("James Martin",     "jamesmartin@example.com",   "Re: Conference Registration","I've completed the registration for the conference next month. The event promises to be a great networking opportunity.\n\nI've also attached the conference schedule for your reference. If there are any specific topics or sessions you'd like me to explore, please let me know.\n\nBest regards,\nJames",                                                      "18 days ago",  true),
        ("Sophia White",     "sophiawhite@example.com",   "Team Dinner",                "Let's have a team dinner next week to celebrate our success. We've achieved some significant milestones, and it's time to acknowledge our hard work and dedication.\n\nI've made reservations at a lovely restaurant. Please confirm your availability and any dietary preferences.\n\nBest,\nSophia",                                                              "24 days ago",  false),
        ("Daniel Johnson",   "danieljohnson@example.com", "Feedback Request",           "I'd like your feedback on the latest project deliverables. We've made significant progress, and I value your input to ensure we're on the right track.\n\nI've attached the deliverables for your review, and I'm particularly interested in any areas where you think we can further enhance the quality or efficiency.\n\nRegards,\nDaniel",                    "31 days ago",  false),
        ("Ava Taylor",       "avataylor@example.com",     "Re: Meeting Agenda",         "Here's the agenda for our meeting next week. I've included all the topics we need to cover, as well as time allocations for each.\n\nIf you have any additional items to discuss or any specific points to address, please let me know and we can integrate them into the agenda.\n\nLooking forward to our meeting!\nAva",                                       "45 days ago",  true),
        ("William Anderson", "williamanderson@example.com","Product Launch Update",      "The product launch is on track. I'll provide an update during our call. We've made substantial progress in the development and marketing of our new product.\n\nI'm excited to share the latest updates with you. Please come prepared with any questions or insights you may have.\n\nBest regards,\nWilliam",                                              "2 months ago", false),
        ("Mia Harris",       "miaharris@example.com",     "Re: Travel Itinerary",       "I've received the travel itinerary. It looks great! I've reviewed the schedule and the accommodations, and everything seems to be in order. I'm looking forward to the trip.\n\nIf there are any specific activities or attractions you recommend at our destination, please feel free to share your suggestions.\n\nExcited for the trip!\nMia",                "2 months ago", true),
        ("Noah Carter",      "noahcarter@example.com",    "Quarterly Report Q3",        "Please find attached the Q3 quarterly report. Revenue is up 12% QoQ, with the enterprise segment performing particularly well.\n\nKey highlights:\n• ARR grew to $4.2M\n• Churn dropped from 3.1% to 2.4%\n• Three new enterprise deals closed\n\nLet me know if you have any questions.\n\nNoah",                                                       "2 months ago", true),
        ("Emma Thompson",    "emmathompson@example.com",  "Design System Review",       "I've completed the design system audit you requested. I found several inconsistencies in the component library that we should address before the next release.\n\nI've documented everything in the attached Figma file. The main areas of concern are spacing tokens, color roles, and typography scale.\n\nEmma",                                              "3 months ago", false),
        ("Liam Davis",       "liamdavis@example.com",     "API Integration Docs",       "The API integration documentation is now complete. I've covered authentication, rate limiting, webhooks, and error handling.\n\nPlease review the docs and let me know if anything is unclear or missing. I'd especially appreciate feedback on the code examples.\n\nThanks,\nLiam",                                                                            "3 months ago", true),
        ("Isabella Moore",   "isabellamoore@example.com", "Sprint Planning Reminder",   "Just a reminder that sprint planning is tomorrow at 10am. Please come prepared with your capacity estimate and a rough priority order for your backlog items.\n\nI've sent the board invite and the pre-read document. Let me know if you have any conflicts.\n\nIsabella",                                                                                  "3 months ago", false),
        ("Mason Clark",      "masonclark@example.com",    "Deployment Issue — Urgent",  "We're seeing 500 errors on production after tonight's deploy. The error rate is about 2% of requests, mostly on the checkout flow.\n\nI've already rolled back the last commit but the errors persist. Can you take a look at the logs and help diagnose?\n\nMason",                                                                                        "4 months ago", false),
        ("Avery Walker",     "averywalker@example.com",   "New Client Onboarding",      "The onboarding call with Acme Corp went well. They're ready to go live next Monday.\n\nAction items:\n1. Provision their workspace\n2. Send welcome email\n3. Schedule training session for 15 people\n\nPlease confirm you can handle items 1 and 2 by Friday.\n\nAvery",                                                                                  "4 months ago", true),
    ];

    // ---- Sent (20) ---------------------------------------------------------
    let sent: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("Me", "me@example.com", "Re: Meeting Tomorrow",          "Hi William,\n\nSounds great! I'll be there at 10am tomorrow. I've prepared a brief deck covering the three main areas we discussed last week.\n\nLooking forward to aligning on the roadmap.\n\nBest,\nMe",                                                                              "just now",     true),
        ("Me", "me@example.com", "Project Status — Week 48",      "Hi Team,\n\nPlease find the weekly project status report attached. We're on track to meet the Q4 deadline.\n\nKey highlights:\n• Feature X completed\n• Integration testing started\n• Docs updated to v2.1\n\nLet me know if you have questions.\n\nBest,\nMe",                        "3 hours ago",  true),
        ("Me", "me@example.com", "Budget Approval Request",        "Hi Finance,\n\nI'm requesting budget approval for the following items in Q1:\n\n• Cloud infrastructure: $12,000\n• Design tools: $3,600\n• Conference tickets: $2,400\n\nTotal: $18,000\n\nPlease let me know if you need any additional justification.\n\nThanks,\nMe",             "1 day ago",    true),
        ("Me", "me@example.com", "Interview Feedback — Senior Dev","Hi Hiring Team,\n\nSharing my feedback from today's interview.\n\nTechnical: Strong — knows Rust, Go, and distributed systems.\nCommunication: Excellent.\nCulture fit: Good match.\n\nRecommendation: Proceed to offer.\n\nMe",                                                   "2 days ago",   true),
        ("Me", "me@example.com", "API Docs Draft v1",              "Hi Liam,\n\nAttached is the first draft of the API documentation. I've covered the core endpoints.\n\nStill missing:\n• Webhook reference\n• Error code catalogue\n• Rate limit tables\n\nFeedback welcome before I continue.\n\nThanks,\nMe",                                        "3 days ago",   true),
        ("Me", "me@example.com", "Re: Design System Review",       "Hi Emma,\n\nThanks for the thorough audit. The inconsistencies you flagged in spacing tokens are definitely worth fixing before the release.\n\nI'll schedule a design sync for next week. Can you send your availability?\n\nBest,\nMe",                                               "5 days ago",   true),
        ("Me", "me@example.com", "Onboarding Checklist",           "Hi Avery,\n\nWorkspace provisioned for Acme Corp — credentials sent to their IT admin.\n\nWelcome email drafted and scheduled for Monday 9am. I'll handle the training scheduling once we confirm headcount.\n\nMe",                                                                 "6 days ago",   true),
        ("Me", "me@example.com", "Hotfix Deploy Complete",         "Hi Mason,\n\nHotfix deployed and 500 errors resolved. Root cause was a null pointer in the checkout controller (commit a3f92c1).\n\nMonitoring for the next hour. Error rate back to 0.01%.\n\nMe",                                                                                    "1 week ago",   true),
        ("Me", "me@example.com", "Q4 OKR Draft",                   "Hi Leadership,\n\nAttached is the Q4 OKR draft for the engineering team.\n\nO1: Improve platform reliability to 99.95% uptime\nO2: Reduce onboarding time by 40%\nO3: Ship ML-powered search beta\n\nFeedback by Friday please.\n\nMe",                                              "2 weeks ago",  true),
        ("Me", "me@example.com", "Re: Sprint Planning Reminder",   "Hi Isabella,\n\nI'll be there. My capacity is 8 story points this sprint — I have two days of on-call.\n\nTop priority items: auth refactor, search indexing, and the accessibility pass.\n\nSee you tomorrow,\nMe",                                                                   "2 weeks ago",  true),
        ("Me", "me@example.com", "Data Export Feature Spec",       "Hi Product,\n\nAttached is the technical spec for the data export feature.\n\nScope: CSV/JSON export from all entity types, background job for large sets, email notification on completion.\n\nEstimate: 6 story points.\n\nMe",                                                       "3 weeks ago",  true),
        ("Me", "me@example.com", "Re: Quarterly Report Q3",        "Hi Noah,\n\nGreat numbers! The 2.4% churn is especially encouraging after the pricing changes.\n\nOne question: the report shows three enterprise deals closed but the CRM shows four. Can you reconcile?\n\nMe",                                                                        "3 weeks ago",  true),
        ("Me", "me@example.com", "Security Audit Response",        "Hi Security Team,\n\nResponding to the audit findings from last month.\n\nAll critical items (3) resolved. High items (7): 5 resolved, 2 in progress. Medium items (12): 9 resolved.\n\nFull remediation report attached.\n\nMe",                                                      "1 month ago",  true),
        ("Me", "me@example.com", "Team Offsite Proposal",          "Hi Team,\n\nProposing a 2-day offsite in January to plan H1 and strengthen collaboration.\n\nSuggested location: Mountain retreat 2h from the office. Agenda includes strategy workshop, team building, and social dinner.\n\nInterested? Please fill in the availability poll.\n\nMe", "1 month ago",  true),
        ("Me", "me@example.com", "Release Notes v2.4.0",           "Hi Stakeholders,\n\nv2.4.0 is live. Release highlights:\n\n• New dashboard with customizable widgets\n• Improved search performance (3x faster)\n• 47 bug fixes\n\nFull changelog at the link below.\n\nMe",                                                                           "5 weeks ago",  true),
        ("Me", "me@example.com", "Vendor Evaluation Results",      "Hi Procurement,\n\nSharing the vendor evaluation for the new monitoring platform.\n\nTop 3:\n1. DataDog — best features, highest cost\n2. Grafana Cloud — best value\n3. New Relic — good but outdated UI\n\nRecommendation: Grafana Cloud.\n\nMe",                                    "6 weeks ago",  true),
        ("Me", "me@example.com", "Performance Review Self-Eval",   "Hi HR,\n\nAttached is my self-evaluation for the annual review cycle.\n\nHighlights: led the platform migration, mentored two junior devs, improved CI speed by 60%.\n\nAreas for growth: stakeholder communication, public speaking.\n\nThanks,\nMe",                                  "2 months ago", true),
        ("Me", "me@example.com", "Re: New Client Onboarding",      "Hi Avery,\n\nTraining session confirmed for Monday 2pm — 15 attendees from Acme Corp.\n\nI've prepared the workshop materials covering core workflows, integrations, and admin settings.\n\nMe",                                                                                        "2 months ago", true),
        ("Me", "me@example.com", "Infrastructure Cost Analysis",   "Hi Finance,\n\nQ3 infrastructure spend: $48,200 — 8% under budget.\n\nSavings from reserved instances: $6,100. Unexpected cost: $3,400 spike in egress fees during launch week.\n\nFull breakdown attached.\n\nMe",                                                                   "3 months ago", true),
        ("Me", "me@example.com", "RFC: Move to Monorepo",          "Hi Engineering,\n\nProposing we consolidate our 11 repos into a single monorepo using Turborepo.\n\nBenefits: atomic commits, shared tooling, simplified dependency management.\nRisks: initial migration (~2 sprints), CI configuration changes.\n\nFeedback by EOW.\n\nMe",           "3 months ago", true),
    ];

    // ---- Favorites (20) ----------------------------------------------------
    let favorites: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("GitHub",          "noreply@github.com",         "Security advisory: CVE-2024-1234",     "A new security advisory has been published for a dependency used in your repository. The vulnerability affects versions < 2.1.4 and could allow an attacker to perform a path traversal attack.\n\nRecommended action: upgrade to 2.1.4 or later.\n\nView advisory on GitHub.",                                                             "1 hour ago",   false),
        ("Hacker News",     "digest@ycombinator.com",     "Top Stories: AI coding tools",         "Top stories for today:\n\n1. We rewrote our backend in Rust (self.post) — 2.3k points\n2. The case against microservices — 1.8k points\n3. How Google Search indexes the web — 1.4k points\n4. Building a database from scratch — 1.2k points",                                                                                             "2 hours ago",  true),
        ("Figma",           "notifications@figma.com",    "New comment on Landing Page v3",       "Emma Thompson commented on frame 'Hero Section':\n\n'The headline font size feels too large on mobile. Let's reduce from 48px to 36px for screens under 768px.'\n\nReply to this comment in Figma.",                                                                                                                                      "3 hours ago",  false),
        ("Vercel",          "noreply@vercel.com",         "Deployment successful: main branch",   "Your deployment to production is live!\n\nProject: acme-dashboard\nBranch: main\nCommit: a4f92c1 — fix: resolve checkout null pointer\nDuration: 2m 14s",                                                                                                                                                                                 "4 hours ago",  true),
        ("Stripe",          "alerts@stripe.com",          "New payout: $12,450.00",               "A payout of $12,450.00 has been initiated to your bank account ending in 4242.\n\nExpected arrival: 2 business days.\nPeriod: Nov 1–30, 2024.\n\nThis payout includes payments from 847 transactions.",                                                                                                                                      "1 day ago",    true),
        ("Linear",          "notify@linear.app",          "5 issues need your attention",         "Issues assigned to you:\n\n• ENG-1234: Fix authentication race condition (P0)\n• ENG-1241: Performance regression in search (P1)\n• ENG-1243: Update dependencies (P2)\n• ENG-1251: Add dark mode toggle (P2)\n• ENG-1259: Mobile viewport bug (P3)",                                                                                     "1 day ago",    false),
        ("AWS",             "aws-billing@amazon.com",     "Your November AWS bill: $3,241.00",    "Your AWS account has been charged $3,241.00 for November 2024.\n\nTop services by cost:\n1. EC2: $1,820\n2. RDS: $690\n3. CloudFront: $380\n4. S3: $210\n5. Other: $141",                                                                                                                                                                 "2 days ago",   true),
        ("Notion",          "team@notion.so",             "David invited you to Engineering Wiki","David Lee has invited you to collaborate on 'Engineering Wiki' in the Acme workspace.\n\nThis workspace contains 47 pages including architecture docs, runbooks, and onboarding guides.\n\nAccept the invitation to get access.",                                                                                                               "3 days ago",   true),
        ("The Pragmatic Eng","newsletter@pragmaticeng.com","Staff eng at a startup vs big tech",  "Issue #94: This week I'm exploring what it actually means to be a staff engineer at a startup vs. a large tech company.\n\nThe role looks similar on paper, but the day-to-day realities are vastly different...\n\nRead the full article on pragmaticengineer.com",                                                                       "4 days ago",   true),
        ("Product Hunt",    "noreply@producthunt.com",    "Top products of the week",             "Top Product of the Week: Cursor AI — the AI-first code editor\n\n2nd: Perplexity Pro — search meets AI\n3rd: Luma AI — video generation\n\nAlso trending: Raycast AI, Linear AI features, Descript 5.0\n\nExplore all products at producthunt.com",                                                                                       "5 days ago",   true),
        ("Cloudflare",      "noreply@cloudflare.com",     "DDoS attack mitigated",                "We detected and mitigated a DDoS attack targeting your domain acme.com.\n\nAttack stats:\n• Peak traffic: 48 Gbps\n• Duration: 23 minutes\n• Requests blocked: 4.2M\n\nYour site experienced no downtime.",                                                                                                                              "6 days ago",   false),
        ("Datadog",         "alerts@datadoghq.com",       "Alert resolved: High error rate",      "[RESOLVED] High error rate on /api/checkout\n\nDuration: 14 minutes (10:32 — 10:46 PM UTC)\nPeak error rate: 2.1%\nAffected requests: ~12,000\n\nThe alert was triggered by commit a3f92c1 and resolved after hotfix deployment.",                                                                                                        "1 week ago",   true),
        ("InfoQ",           "newsletter@infoq.com",       "This week in software architecture",   "Top articles this week:\n\n• Event-driven architecture patterns in production\n• Lessons learned from 5 years with Kubernetes\n• Why we moved from gRPC to GraphQL\n• The database internals you need to know",                                                                                                                           "1 week ago",   true),
        ("Loom",            "notifications@loom.com",     "Emma shared a video with you",         "Emma Thompson shared a new Loom with you:\n\n'Design review walkthrough — Sprint 23'\nDuration: 8:34\n\nEmma says: 'Here's the walkthrough of all design changes for this sprint. Would love your feedback before we go into implementation.'",                                                                                              "2 weeks ago",  false),
        ("Google Analytics","noreply@google.com",         "Monthly analytics report: November",   "Your November analytics summary for acme.com:\n\nUsers: 42,391 (+18% MoM)\nSessions: 68,221 (+14%)\nBounce rate: 42% (-3pp)\nAvg session duration: 3m 24s\n\nTop pages: /features, /pricing, /blog",                                                                                                                                    "2 weeks ago",  true),
        ("Slack",           "feedback@slack.com",         "Your Slack workspace is growing!",     "Great news — your Acme workspace now has 50 members!\n\nThis month's stats:\n• 24,891 messages sent\n• 847 files shared\n• 1,204 emoji reactions\n\nTip: Channels with 10+ members see 40% higher engagement.",                                                                                                                              "3 weeks ago",  true),
        ("Dribbble",        "noreply@dribbble.com",       "Emma liked 12 of your shots",          "Emma Thompson liked 12 of your design shots!\n\nMost liked: 'Dashboard dark mode', 'Mobile onboarding flow', 'Settings redesign'\n\nYou now have 847 followers.",                                                                                                                                                                         "1 month ago",  true),
        ("Stack Overflow",  "noreply@stackoverflow.com",  "Your answer was accepted",             "Congratulations! Your answer to 'How to handle borrow checker errors with closures in Rust?' has been accepted.\n\nYou earned:\n+15 reputation\n+2 bonus from upvotes\n\nYour total reputation is now 4,821.",                                                                                                                             "2 months ago", true),
        ("AppSumo",         "deals@appsumo.com",          "Deal ending: Notion alternative 90% off","Deal ending in 24 hours!\n\nNotionly — the smart workspace for teams\nLifetime deal for $69 (reg. $899/year)\n\nFeatures: unlimited docs, databases, team collaboration, API access, custom domains.\n\nOver 2,000 customers already on board.",                                                                                           "2 months ago", true),
        ("Substack",        "hello@substack.com",         "New post from Lenny's Newsletter",     "Lenny Rachitsky just published:\n\n'The 7 habits of highly effective PMs'\n\nIn today's issue: why the best PMs I know all obsess over the same handful of habits — and how you can build them too.\n\nRead on Substack.",                                                                                                                 "2 months ago", true),
    ];

    // ---- Trash (20) --------------------------------------------------------
    let trash: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("Promo Bot",        "deals@promobot.com",         "50% OFF everything — Today only!",     "FLASH SALE — Get 50% off ALL products for the next 24 hours!\n\nUse code SAVE50 at checkout. No minimum purchase required.\n\nShop now before this deal expires. Offer cannot be combined with other promotions.",                                                                                                                       "1 day ago",    false),
        ("Survey Team",      "surveys@noreply.com",        "You have been selected!",              "Dear valued customer,\n\nYou have been selected to participate in a 5-minute survey.\n\nAs a thank you, you'll be entered into a drawing for a $500 Amazon gift card.\n\nClick here to start the survey.",                                                                                                                                 "2 days ago",   true),
        ("Newsletter",       "unsubscribe@news42.com",     "Your weekly digest",                   "This week in news:\n\n• Markets reach all-time highs\n• Tech layoffs continue\n• New AI tool promises to replace developers (again)\n• Climate summit reaches historic agreement\n• Space telescope captures farthest galaxy",                                                                                                           "3 days ago",   true),
        ("Marketing",        "noreply@store99.com",        "Re: Your abandoned cart",              "Hey there!\n\nYou left something in your cart.\n\nYour cart contains:\n• Wireless earbuds ($79.99)\n\nDon't miss out! Complete your purchase before we run out of stock.\n\nP.S. Use code COMEBACK10 for an extra 10% off.",                                                                                                               "4 days ago",   true),
        ("LinkedSpam",       "noreply@linkedin.com",       "10 people viewed your profile",        "Great news! 10 people viewed your profile this week.\n\nYou appeared in searches for:\n• Senior Software Engineer\n• Rust Developer\n• Backend Engineer\n\nUpgrade to Premium to see who viewed your profile.",                                                                                                                           "5 days ago",   true),
        ("Support Bot",      "support@oldapp.io",          "Your trial is expiring",               "Hi there,\n\nYour free trial of OldApp is expiring in 3 days.\n\nUpgrade now to keep access to:\n• Unlimited projects\n• Team collaboration\n• Priority support\n\nSpecial offer: 20% off your first month with code STAY20.",                                                                                                              "6 days ago",   true),
        ("Spam Corp",        "lottery@winbig.example",     "Congratulations! You won!",            "CONGRATULATIONS!\n\nYou have been selected as the winner of our international lottery!\n\nYour prize: $1,500,000 USD\n\nTo claim your prize, please provide your bank account details within 48 hours.",                                                                                                                                  "1 week ago",   false),
        ("Auto-Notify",      "notify@oldservice.com",      "Your subscription renewed",            "Your annual subscription to OldService has been renewed for $299.00.\n\nIf you didn't authorize this charge, please contact our billing team within 7 days.\n\nAccount ID: 884231.",                                                                                                                                                      "1 week ago",   true),
        ("Phisher",          "security@bank-secure.example","Urgent: Verify your account",         "Dear customer,\n\nWe have detected suspicious activity on your account. Your account has been temporarily limited.\n\nTo restore full access, please verify your identity by clicking the link below and entering your credentials within 24 hours.",                                                                                      "2 weeks ago",  false),
        ("Old Colleague",    "mark@oldcompany.com",        "Catching up",                          "Hey!\n\nI know it's been ages. I saw you're at Acme now — congrats!\n\nI'm selling a great opportunity to build passive income. Only a few spots left in my team. Interested in a quick call this week?\n\nMark",                                                                                                                       "2 weeks ago",  true),
        ("Recruitment Bot",  "jobs@hireme.example",        "Exciting opportunity for you!",        "Hi,\n\nI came across your profile and think you'd be a great fit for a Senior Developer role at a fintech startup.\n\nCompensation: $200k-$250k + equity\nLocation: Remote\nStack: Java, AWS, Kubernetes\n\nInterested? Reply with your resume.",                                                                                           "3 weeks ago",  true),
        ("Mailing List",     "list@community.example",     "Re: Re: Re: Question",                 "Thanks for reaching out!\n\nYour message has been forwarded to our mailing list of 50,000+ members. If you'd like to respond to the thread, reply to this email.\n\nRemember: be respectful and follow the community guidelines.",                                                                                                        "1 month ago",  true),
        ("SaaS Trial",       "hello@newapp.example",       "Your 7-day trial starts now!",         "Welcome to NewApp!\n\nYour 7-day free trial has started. You can:\n• Create unlimited projects\n• Invite your team\n• Connect 50+ integrations\n\nAfter 7 days, you'll be automatically upgraded to our $49/month plan.",                                                                                                                 "1 month ago",  true),
        ("Marketing",        "news@brandclub.example",     "Members-only sale this weekend",       "This weekend only: exclusive 40% off sale for members.\n\nFeatured deals:\n• Smartwatch series 4 — $199 (was $329)\n• Noise-canceling headphones — $149 (was $249)\n• Portable charger — $39 (was $65)",                                                                                                                                "6 weeks ago",  true),
        ("System",           "noreply@oldplatform.com",    "Your data export is ready",            "Your account data export from OldPlatform is ready for download.\n\nThe export includes: profile data, posts, connections, and messages.\n\nThis link expires in 24 hours. After that, you'll need to request a new export.",                                                                                                              "2 months ago", true),
        ("Marketer",         "deals@flashsale.example",    "Lightning deal — 2 hours left!",       "LIGHTNING DEAL — Only 2 hours remaining on these prices!\n\n• Premium VPN — $1.99/month\n• Password manager — $1.00/month\n• Cloud storage 2TB — $1.49/month\n\nBundle all 3 for $3.99/month. Offer expires at midnight!",                                                                                                              "2 months ago", true),
        ("Unknown",          "bounce@unknown.example",     "Delivery failure notification",        "This message was created automatically by mail delivery software.\n\nA message that you sent could not be delivered to one or more of its recipients. This is a permanent error.\n\nThe following address(es) failed: unknown@nodomain.example\nReason: 550 5.1.1 The email account does not exist.",                                     "2 months ago", true),
        ("Alumni Network",   "events@university.example",  "Annual alumni reunion — save the date","Dear Alumni,\n\nWe are pleased to invite you to our Annual Alumni Reunion on March 15, 2025.\n\nEvent highlights:\n• Welcome reception\n• Campus tours\n• Networking dinner\n• Guest speaker: Dr. Patricia Chen on 'The Future of Technology'\n\nRSVP by February 28.",                                                                "3 months ago", true),
        ("Newsletter",       "weekly@techdigest.example",  "Weekend reading: 15 links",            "Your weekend reading list:\n\n1. How I reduced AWS costs by 70%\n2. The end of the junior developer?\n3. Building in public: 6 months later\n4. Database myths you probably believe\n5. Why remote teams outperform in-office teams\n...and 10 more",                                                                                   "3 months ago", true),
        ("System Alert",     "alert@legacysystem.example", "Critical: Password will expire",       "Your password for LegacySystem will expire in 3 days.\n\nPlease log in and change your password before the expiry date to avoid being locked out.\n\nIf you no longer use this system, please contact IT to deactivate your account.",                                                                                                 "4 months ago", true),
    ];

    // ---- Personal (20) -----------------------------------------------------
    let personal: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("Mom",             "mom@family.example",         "Weekend dinner?",                      "Hi sweetheart!\n\nYour dad and I were thinking of having everyone over for Sunday dinner. I'm making your favorite — roast chicken with all the trimmings.\n\nCan you make it? Let me know if you're bringing anyone! I'll make extra.\n\nLove,\nMom",                                                                                   "1 hour ago",   false),
        ("Jake (Brother)",  "jake@family.example",        "Fantasy league drama",                 "Dude, did you see what happened in the fantasy league last night?? Tom's team came back from 40 points down in the final quarter to win on a last-minute touchdown.\n\nI'm now 2 games out of first place and the playoffs start next week.\n\nJake",                                                                                       "2 hours ago",  false),
        ("Sarah Chen",      "sarah.chen@gmail.example",   "Photos from the hike!",                "Hey!\n\nFinally got around to editing the photos from last weekend's hike. I've shared them in the album link below.\n\nFavorites: the summit shot and the one at the waterfall. You look great in that one btw!\n\nLet's plan another trip soon — maybe the coastal trail?\n\nSarah",                                                   "1 day ago",    true),
        ("Alex Rivera",     "alex.r@gmail.example",       "Movie tonight?",                       "Hey, are you free tonight? A group of us are thinking of catching the new Nolan film — the 8pm showing at the downtown theater.\n\nIt's been getting incredible reviews. Total mind-bender apparently.\n\nLet me know by 6pm if you're in!\n\nAlex",                                                                                     "2 days ago",   true),
        ("Jordan Kim",      "jordan.k@gmail.example",     "Re: Book club — this month's pick",    "I finally finished 'The Algorithm Will See You Now' and WOW.\n\nThe last 50 pages completely reframed everything that came before. I have so many questions.\n\nAre you bringing the discussion questions? I'll bring wine.\n\nSee you Thursday!\n\nJordan",                                                                             "3 days ago",   false),
        ("Taylor Wu",       "taylor.wu@gmail.example",    "Apartment search update",              "Good news! I found a place I really like in the South End. 2BR, 1BA, in-unit laundry, bike storage, and just 10 min walk from the park.\n\nDownside: it's $400 over budget. Sending you the listing — thoughts? Is it worth stretching a little for the right place?\n\nTaylor",                                                      "4 days ago",   true),
        ("Casey Morgan",    "casey.m@gmail.example",      "NYC trip recap!",                      "Back from NYC and absolutely exhausted in the best way!\n\nHighlights: the High Line at sunset, that tiny ramen place in the East Village, and unexpectedly stumbling into a free concert in Central Park.\n\nAlready planning the next trip — thinking Montreal in the spring? You in?\n\nCasey",                                   "5 days ago",   true),
        ("Riley Park",      "riley.p@gmail.example",      "Recommendation letter?",               "Hi!\n\nI hope this doesn't feel too out of the blue. I'm applying for a fellowship and I need three recommendation letters. You immediately came to mind because you've seen my work up close over the years.\n\nWould you be willing to write one? The deadline is December 20.\n\nRiley",                                            "1 week ago",   false),
        ("Morgan Lee",      "morgan.l@gmail.example",     "Your birthday plans?",                 "It's coming up next month and I refuse to let it pass without celebrating properly.\n\nI'm thinking we do a proper dinner — that new place in the arts district. Or we could rent out the rooftop bar on a Friday night.\n\nWhat do you prefer? This is YOUR day, we do it your way.\n\nMorgan",                                       "1 week ago",   true),
        ("Jordan Kim",      "jordan.k@gmail.example",     "Job update",                           "Big news — I got the offer! Senior PM role at the fintech startup I've been interviewing with for two months.\n\n35% salary increase, fully remote, and meaningful equity.\n\nI think I'm going to accept. Coffee this week to debrief?\n\nJordan",                                                                                    "2 weeks ago",  true),
        ("Dad",             "dad@family.example",         "Quick question about your car",        "Hey kiddo,\n\nI was wondering if you've had the oil changed recently. I know you're busy so just making sure.\n\nAlso: I found those old baseball cards in the attic. Some of them might actually be worth something — want me to bring them next time we see you?\n\nDad",                                                            "2 weeks ago",  true),
        ("Sarah Chen",      "sarah.chen@gmail.example",   "Apartment warming party!",             "SAVE THE DATE!\n\nI'm finally having my apartment warming party! February 8th, 7pm onwards.\n\nAddress: 142 Maple Street, Unit 4B\n\nBring something to share and good vibes only. RSVP by Feb 1st so I can plan food.\n\nSarah",                                                                                                      "3 weeks ago",  true),
        ("Alex Rivera",     "alex.r@gmail.example",       "That restaurant recommendation",       "So I finally tried the place you told me about and you were absolutely right — the duck confit was insane.\n\nWe ended up staying for 3 hours. Great wine list too.\n\nAlready planning to go back with the whole group. Good call!\n\nAlex",                                                                                           "1 month ago",  true),
        ("Casey Morgan",    "casey.m@gmail.example",      "Re: Holiday plans",                    "I'm going to my parents' place for Christmas week but I'll be back for New Year's Eve.\n\nAre you doing anything for NYE? A few of us might rent a cabin upstate and do a small group thing. Way better than fighting crowds in the city.\n\nCasey",                                                                                   "1 month ago",  true),
        ("Riley Park",      "riley.p@gmail.example",      "Thank you!",                           "I just got the news — I GOT THE FELLOWSHIP!\n\nI'm honestly in shock. 300 applicants and I was one of 12 selected.\n\nYour recommendation letter clearly made a difference. I can't thank you enough. This is going to change my trajectory completely.\n\nI owe you a very nice dinner.\n\nRiley",                                   "5 weeks ago",  false),
        ("Taylor Wu",       "taylor.wu@gmail.example",    "Signed the lease!",                    "I did it — I signed the lease on the South End apartment!\n\nMoving in January 15th. I'm going to need help moving some furniture if you're free that weekend?\n\nI'll provide pizza, beer, and eternal gratitude.\n\nTaylor",                                                                                                        "6 weeks ago",  true),
        ("Morgan Lee",      "morgan.l@gmail.example",     "Pic from last weekend",                "Just found this gem from the farmer's market last weekend.\n\nYour face when you found out they were out of the sourdough loaves is PRICELESS. I'm framing this.\n\nP.S. I went back Tuesday and got one for you — bringing it Thursday.\n\nMorgan",                                                                                "2 months ago", true),
        ("Jake (Brother)",  "jake@family.example",        "Mom's birthday — coordinate?",         "Hey, mom's birthday is coming up March 12th. I was thinking we coordinate on a gift — maybe a weekend trip somewhere?\n\nShe mentioned wanting to visit that little town up the coast. I can handle booking, you chip in for the cost?\n\nLet me know!\n\nJake",                                                                      "2 months ago", true),
        ("Jordan Kim",      "jordan.k@gmail.example",     "First week done!",                     "Week one at the new job: survived!\n\nSo much context to absorb but the team is great and the product is genuinely interesting. Already shipped a small fix on day 3 which felt amazing.\n\nDefinitely picked the right move. Thanks for the pep talk last month when I was wavering.\n\nJordan",                                   "3 months ago", true),
        ("Mom",             "mom@family.example",         "Recipe I promised you!",               "Here it is finally — the chicken marinade recipe! I've been making this for 30 years.\n\nIngredients: lemon juice, garlic, olive oil, rosemary, thyme, salt, pepper. Marinate overnight. Roast at 375F for 45 min per pound.\n\nThe secret is to put butter under the skin!\n\nCall me soon!\n\nMom",                               "3 months ago", true),
    ];

    // ---- Work (20) ---------------------------------------------------------
    let work: &[(&str, &str, &str, &str, &str, bool)] = &[
        ("Grace Liu",       "grace.liu@acme.com",         "Re: Conference Registration",          "Hi,\n\nI've completed the registration for the upcoming tech conference. The early bird discount was successfully applied — we saved about $200 per attendee.\n\nSchedule highlights have been forwarded to the team calendar.\n\nGrace",                                                                                                "1 week ago",   false),
        ("Priya Patel",     "priya.p@acme.com",           "Accessibility audit results",          "Hi Team,\n\nI've completed the accessibility audit for the Q4 release candidate.\n\nFindings:\n• 2 critical: missing ARIA labels on modal dialogs\n• 5 high: color contrast failures\n• 8 medium: keyboard navigation gaps\n\nAll issues documented in the Linear board.\n\nPriya",                                                 "2 days ago",  false),
        ("Tom Bradley",     "tom.b@acme.com",             "DB migration plan review",             "Hi,\n\nCan you review the migration plan before we run it on staging?\n\nMain concern: the index rebuild on the events table (38M rows) will lock the table for ~15 min. I want your eyes on the rollback procedure in section 3.\n\nTom",                                                                                              "3 days ago",   false),
        ("Nina Hassan",     "nina.h@acme.com",            "Design sprint kickoff — Monday",       "Hi Team,\n\nMonday we kick off the design sprint for the new onboarding flow. We'll spend 5 days exploring the problem space and prototype-testing.\n\nPlease come with:\n• User pain points you've heard\n• Competitor examples\n• Your biggest hunches\n\nSee you at 9am!\n\nNina",                                                 "4 days ago",   true),
        ("Kevin Zhao",      "kevin.z@acme.com",           "Post-mortem: Search outage",           "Hi Team,\n\nFinal post-mortem for last Tuesday's search outage (2 hours downtime, 18% of users affected).\n\nRoot cause: Elasticsearch node OOM after index size grew beyond threshold.\nFix: Added circuit breaker + automatic index rotation.\nPrevention: Added monitoring alert at 70% capacity.\n\nKevin",                       "5 days ago",   true),
        ("Zoe Fischer",     "zoe.f@acme.com",             "New team member starting Monday!",     "Hi Team,\n\nI'm thrilled to announce that Carlos Mendoza will be joining us as a Senior Backend Engineer starting Monday!\n\nCarlos comes from Shopify where he worked on their order processing platform. He'll be tackling our infrastructure backlog.\n\nWelcome Carlos!\n\nZoe",                                                   "6 days ago",   true),
        ("Marcus Johnson",  "marcus.j@acme.com",          "Client call notes — BigCorp deal",     "Team,\n\nCall notes from today's BigCorp enterprise negotiation:\n\n• They want custom SLAs (99.99% uptime)\n• Need SOC 2 Type II cert by Q1\n• Security questionnaire due next Friday\n• Decision maker: VP Eng, not CTO\n\nNext step: security questionnaire + legal review of enterprise addendum.\n\nMarcus",                   "1 week ago",   true),
        ("Priya Patel",     "priya.p@acme.com",           "Mobile app review screenshots",        "Hi,\n\nSubmitting the mobile app screenshots for the App Store review. All screens updated to reflect the new design system.\n\nChanges:\n• Updated onboarding illustrations\n• New dark mode screenshots\n• iPad-specific layouts added\n\nFinger crossed for approval!\n\nPriya",                                                   "2 weeks ago",  true),
        ("Tom Bradley",     "tom.b@acme.com",             "Redis caching strategy",               "Hi,\n\nI've been working on a caching strategy proposal for the user sessions layer. Current database load from session reads is 40% of total queries.\n\nProposed: Redis cluster with 15-minute TTL, write-through cache on login, invalidation on logout.\n\nEstimated query reduction: 60-70%.\n\nTom",                             "2 weeks ago",  false),
        ("Nina Hassan",     "nina.h@acme.com",            "Design sprint — Day 5 results",        "Hi Team,\n\nWrap-up from the design sprint.\n\nWe tested 3 concepts with 8 users. Clear winner: the progressive disclosure approach (Option B) — 7 of 8 preferred it.\n\nKey insight: users don't want a 'complete your profile' prompt; they want to see value first.\n\nMoving forward with Option B.\n\nNina",                   "3 weeks ago",  true),
        ("Grace Liu",       "grace.liu@acme.com",         "SOC 2 audit prep checklist",           "Hi Team,\n\nThe SOC 2 Type II audit starts in 6 weeks. Preparation checklist:\n\n• Access review (Tom, due Dec 15)\n• Vendor risk assessments (Marcus, due Dec 20)\n• Encryption key rotation (Kevin, due Jan 5)\n• Policy updates (Nina, due Jan 10)\n\nGrace",                                                                   "1 month ago",  false),
        ("Kevin Zhao",      "kevin.z@acme.com",           "K8s cluster upgrade complete",         "Hi Team,\n\nThe Kubernetes upgrade from 1.27 to 1.29 is complete across all environments.\n\nAll workloads healthy. No unexpected regressions detected. API deprecations from 1.28 were handled in the pre-upgrade migration.\n\nMonitoring for 48h before we close the ticket.\n\nKevin",                                           "1 month ago",  true),
        ("Zoe Fischer",     "zoe.f@acme.com",             "Eng hiring: 3 new positions open",     "Hi Team,\n\nWe're expanding! Three new engineering positions are now open:\n\n• Senior Backend Engineer (Rust)\n• ML Engineer — search relevance\n• DevOps/Platform Engineer\n\nPlease share with your network. Employee referrals get a $5k bonus.\n\nZoe",                                                                          "5 weeks ago",  true),
        ("Marcus Johnson",  "marcus.j@acme.com",          "BigCorp deal closed!",                 "GREAT NEWS!\n\nBigCorp signed the enterprise contract! Annual deal value: $480k. Largest deal in company history.\n\nShoutouts to:\n• Legal (turnaround on addendum in 48h)\n• Security (SOC 2 readiness docs)\n• Engineering (custom SLA commitments)\n\nCelebration lunch tomorrow!\n\nMarcus",                                   "6 weeks ago",  false),
        ("Priya Patel",     "priya.p@acme.com",           "App Store approved!",                  "THE APP IS LIVE!\n\nAfter 3 rejections, App Store finally approved v2.1.0!\n\nChanges that got it over the line: updated privacy labels, removed the 'mandatory' from account creation flow, and added a guest mode.\n\nMarketing team is ready to announce.\n\nPriya",                                                               "2 months ago", true),
        ("Tom Bradley",     "tom.b@acme.com",             "Database performance report",          "Hi,\n\nMonthly DB performance report for November.\n\nTop slow queries fixed: 7 (avg improvement: 4.3x)\nCache hit rate: 94.2% (+2.1pp)\nStorage growth: 180 GB (+12%)\nReplication lag: <100ms\n\nOne concern: the reports table is growing fast. May need to partition by date in Q1.\n\nTom",                                     "2 months ago", true),
        ("Nina Hassan",     "nina.h@acme.com",            "New brand guidelines shipped",         "Hi Team,\n\nThe updated brand guidelines are now live in Figma and the design system.\n\nKey changes:\n• New typeface: Inter replaces Roboto\n• Updated color palette (better WCAG AA compliance)\n• Refined icon style\n• New illustration system\n\nMigration guide in Notion.\n\nNina",                                              "3 months ago", true),
        ("Grace Liu",       "grace.liu@acme.com",         "SOC 2 audit — PASSED!",                "FANTASTIC NEWS!\n\nWe have officially achieved SOC 2 Type II certification! Zero exceptions found during the audit period.\n\nThis is a huge milestone for our enterprise sales motion. BigCorp and our other enterprise prospects have been notified.\n\nSpecial thanks to everyone who contributed.\n\nGrace",                       "3 months ago", true),
        ("Kevin Zhao",      "kevin.z@acme.com",           "2025 infrastructure roadmap",          "Hi Team,\n\nI've drafted the 2025 infrastructure roadmap for review.\n\nMajor themes:\n• Multi-region deployment (H1)\n• Zero-trust network architecture (H1)\n• Real-time analytics pipeline (H2)\n• AI inference infrastructure (H2)\n\nEstimated headcount: +2 platform engineers.\n\nKevin",                                   "4 months ago", true),
        ("Zoe Fischer",     "zoe.f@acme.com",             "Team awards: Q4 results",              "Hi Team,\n\nQ4 team awards time!\n\nMVP: Tom Bradley — Redis caching work cut DB load by 65%\nRising Star: Carlos Mendoza — incredible first quarter\nTeam Player: Priya Patel — unblocked App Store approval\nInnovation: Kevin Zhao — K8s upgrade with zero downtime\n\nCongrats all!\n\nZoe",                                   "4 months ago", true),
    ];

    for (name, email, subject, body, received, is_read) in inbox {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Inbox,
            is_read: *is_read,
        });
    }
    for (name, email, subject, body, received, is_read) in sent {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Sent,
            is_read: *is_read,
        });
    }
    for (name, email, subject, body, received, is_read) in favorites {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Favorites,
            is_read: *is_read,
        });
    }
    for (name, email, subject, body, received, is_read) in trash {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Trash,
            is_read: *is_read,
        });
    }
    for (name, email, subject, body, received, is_read) in personal {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Personal,
            is_read: *is_read,
        });
    }
    for (name, email, subject, body, received, is_read) in work {
        v.push(Mail {
            from_name: name,
            from_email: email,
            subject,
            body,
            received,
            folder: MailFolder::Work,
            is_read: *is_read,
        });
    }

    v
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn avatar_color(name: &str) -> egui::Color32 {
    const COLORS: &[egui::Color32] = &[
        egui::Color32::from_rgb(239, 68, 68),
        egui::Color32::from_rgb(249, 115, 22),
        egui::Color32::from_rgb(34, 197, 94),
        egui::Color32::from_rgb(59, 130, 246),
        egui::Color32::from_rgb(168, 85, 247),
        egui::Color32::from_rgb(236, 72, 153),
        egui::Color32::from_rgb(14, 165, 233),
    ];
    let hash = name.bytes().fold(0usize, |a, b| a.wrapping_add(b as usize));
    COLORS[hash % COLORS.len()]
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn truncate(s: &str, max_chars: usize) -> &str {
    s.char_indices().nth(max_chars).map_or(s, |(i, _)| &s[..i])
}

// ---------------------------------------------------------------------------
// Navigation items
// ---------------------------------------------------------------------------

#[cfg(test)]
const ITEMS: &[(&str, &str)] = &[
    ("inbox", "Inbox"),
    ("send", "Sent"),
    ("favorite", "Favorites"),
    ("delete", "Trash"),
    ("label", "Personal"),
    ("label", "Work"),
];

const MAIL_LIST_W: f32 = 300.0;
const DRAWER_W: f32 = 360.0;

// ---------------------------------------------------------------------------
// Window state
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub struct DrawerWindow {
    pub open: bool,
    drawer_expanded: bool,
    selected_idx: usize,
    mails: Vec<Mail>,
    selected_mail: Option<usize>,
    reply_text: String,
}

impl Default for DrawerWindow {
    fn default() -> Self {
        Self {
            open: false,
            drawer_expanded: true,
            selected_idx: 0,
            mails: sample_mails(),
            selected_mail: None,
            reply_text: String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Main impl
// ---------------------------------------------------------------------------

impl DrawerWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Navigation Drawer Stories")
            .open(&mut open)
            .default_size([1200.0, 780.0])
            .show(ctx, |ui| {
                self.render_controls(ui);
                ui.separator();
                ui.add_space(4.0);
                self.render_demo(ui);
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Navigation Drawer");
            if ui.add(MaterialButton::filled("Spec").small()).clicked() {
                let _ =
                    webbrowser::open("https://m3.material.io/components/navigation-drawer/specs");
            }
        });
    }

    fn render_demo(&mut self, ui: &mut Ui) {
        // Mail content always fills full available width — drawer is an overlay
        let content_rect = ui.available_rect_before_wrap();
        ui.allocate_rect(content_rect, egui::Sense::hover());

        // Separator between list and viewer
        let sep_x = content_rect.min.x + MAIL_LIST_W;
        ui.painter().line_segment(
            [
                egui::pos2(sep_x, content_rect.min.y),
                egui::pos2(sep_x, content_rect.max.y),
            ],
            Stroke::new(1.0_f32, ui.visuals().window_stroke().color),
        );

        let list_rect =
            egui::Rect::from_min_max(content_rect.min, egui::pos2(sep_x, content_rect.max.y));
        let viewer_rect = egui::Rect::from_min_max(
            egui::pos2(sep_x + 1.0, content_rect.min.y),
            content_rect.max,
        );

        // Mail list (full width, always visible)
        let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
        self.render_mail_list(&mut list_ui);

        // Mail viewer (full width, always visible)
        let mut viewer_ui = ui.new_child(egui::UiBuilder::new().max_rect(viewer_rect));
        self.render_mail_viewer(&mut viewer_ui);

        // ---- Drawer overlay (z-layer: Foreground) --------------------------
        if self.drawer_expanded {
            // Scrim painted at Window layer (behind Foreground Area)
            ui.painter().rect_filled(
                content_rect,
                egui::CornerRadius::ZERO,
                egui::Color32::from_black_alpha(64),
            );

            let drawer_rect = egui::Rect::from_min_size(
                content_rect.min,
                egui::vec2(DRAWER_W, content_rect.height()),
            );
            let ctx2 = ui.ctx().clone();

            egui::Area::new(egui::Id::new("nav_drawer_overlay"))
                .order(egui::Order::Foreground)
                .fixed_pos(content_rect.min)
                .show(&ctx2, |ui| {
                    let bg = ui.visuals().panel_fill;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(DRAWER_W, drawer_rect.height()),
                        ),
                        egui::CornerRadius::ZERO,
                        bg,
                    );
                    ui.set_min_size(egui::vec2(DRAWER_W, drawer_rect.height()));
                    ui.set_max_size(egui::vec2(DRAWER_W, drawer_rect.height()));
                    self.render_expanded(ui);
                });

            // Collapse on click outside the drawer rect
            let scrim_clicked = ctx2.input(|i| {
                i.pointer.button_released(egui::PointerButton::Primary)
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| content_rect.contains(p) && !drawer_rect.contains(p))
            });
            if scrim_clicked {
                self.drawer_expanded = false;
            }
        }
    }

    // ---- Navigation drawer: expanded state ---------------------------------

    fn render_expanded(&mut self, ui: &mut Ui) {
        let hamburger = crate::material_symbol::material_symbol_text("menu");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            if ui
                .add(egui::Button::new(hamburger).frame(false))
                .on_hover_text("Collapse drawer")
                .clicked()
            {
                self.drawer_expanded = false;
            }
        });

        let sel = Arc::new(AtomicUsize::new(self.selected_idx));
        let (s0, s1, s2, s3, s4, s5) = (
            sel.clone(),
            sel.clone(),
            sel.clone(),
            sel.clone(),
            sel.clone(),
            sel.clone(),
        );

        let inbox_unread = self
            .mails
            .iter()
            .filter(|m| m.folder == MailFolder::Inbox && !m.is_read)
            .count();

        let prev_idx = self.selected_idx;
        let mut always_open = true;

        let inbox_badge = (inbox_unread > 0).then(|| inbox_unread.to_string());
        let mut inbox_item = DrawerItem::new("Inbox")
            .icon("inbox")
            .active(self.selected_idx == 0)
            .on_click(move || s0.store(0, Ordering::SeqCst));
        if let Some(badge) = inbox_badge {
            inbox_item = inbox_item.badge(badge);
        }

        let mail_items = vec![
            inbox_item,
            DrawerItem::new("Sent")
                .icon("send")
                .active(self.selected_idx == 1)
                .on_click(move || s1.store(1, Ordering::SeqCst)),
            DrawerItem::new("Favorites")
                .icon("favorite")
                .active(self.selected_idx == 2)
                .on_click(move || s2.store(2, Ordering::SeqCst)),
            DrawerItem::new("Trash")
                .icon("delete")
                .active(self.selected_idx == 3)
                .on_click(move || s3.store(3, Ordering::SeqCst)),
        ];

        let label_items = vec![
            DrawerItem::new("Personal")
                .icon("label")
                .active(self.selected_idx == 4)
                .on_click(move || s4.store(4, Ordering::SeqCst)),
            DrawerItem::new("Work")
                .icon("label")
                .active(self.selected_idx == 5)
                .on_click(move || s5.store(5, Ordering::SeqCst)),
        ];

        ui.add(
            MaterialDrawer::new(DrawerVariant::Permanent, &mut always_open)
                .header("Mail", Some("all destinations"))
                .section(Some("Mail"), mail_items)
                .section(Some("Labels"), label_items),
        );

        let new_idx = sel.load(Ordering::SeqCst);
        if new_idx != prev_idx {
            self.selected_idx = new_idx;
            self.selected_mail = None;
        }
    }

    // ---- Navigation rail: collapsed (preserved for direct testing) ---------
    #[allow(dead_code)]
    fn render_collapsed(&mut self, ui: &mut Ui) {
        let selected = &mut self.selected_idx;
        let expanded = &mut self.drawer_expanded;
        ui.add(
            NavigationRail::new(selected)
                .header(move |ui| {
                    let hamburger = crate::material_symbol::material_symbol_text("menu");
                    if ui
                        .add(egui::Button::new(hamburger).frame(false))
                        .on_hover_text("Expand drawer")
                        .clicked()
                    {
                        *expanded = true;
                    }
                })
                .item(
                    NavigationItem::new("inbox", "Inbox")
                        .badge(NavigationBadge::Large("128".into())),
                )
                .item(NavigationItem::new("send", "Sent"))
                .item(NavigationItem::new("favorite", "Favorites"))
                .item(NavigationItem::new("delete", "Trash"))
                .item(NavigationItem::new("label", "Personal"))
                .item(NavigationItem::new("label", "Work")),
        );
    }

    // ---- Mail list (left panel) --------------------------------------------

    fn render_mail_list(&mut self, ui: &mut Ui) {
        let folder = folder_for(self.selected_idx);
        let label = folder_label(self.selected_idx);
        let unread_count = self
            .mails
            .iter()
            .filter(|m| m.folder == folder && !m.is_read)
            .count();

        // Header: hamburger (when drawer closed) + folder name + unread count
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if !self.drawer_expanded {
                let hamburger = crate::material_symbol::material_symbol_text("menu");
                if ui
                    .add(egui::Button::new(hamburger).frame(false))
                    .on_hover_text("Open drawer")
                    .clicked()
                {
                    self.drawer_expanded = true;
                }
                ui.add_space(4.0);
            } else {
                ui.add_space(12.0);
            }
            ui.label(RichText::new(label).strong().size(15.0));
            if unread_count > 0 {
                ui.label(RichText::new(format!("({unread_count})")).size(12.0).weak());
            }
        });
        ui.add_space(4.0);
        ui.separator();

        let mut clicked_idx: Option<usize> = None;
        ScrollArea::vertical()
            .id_salt("mail_list_scroll")
            .show(ui, |ui| {
                for (global_idx, mail) in self.mails.iter().enumerate() {
                    if mail.folder != folder {
                        continue;
                    }
                    let selected = Some(global_idx) == self.selected_mail;
                    if render_mail_row(ui, mail, selected) {
                        clicked_idx = Some(global_idx);
                    }
                }
            });

        if let Some(idx) = clicked_idx {
            self.selected_mail = Some(idx);
            self.mails[idx].is_read = true;
        }
    }

    // ---- Mail viewer (right panel) -----------------------------------------

    fn render_mail_viewer(&mut self, ui: &mut Ui) {
        let Some(mail_idx) = self.selected_mail else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Select a message to read").weak().size(14.0));
            });
            return;
        };

        let mail = self.mails[mail_idx].clone();
        let rect = ui.max_rect();

        if !rect.is_finite() || rect.width() < 2.0 || rect.height() < 2.0 {
            return;
        }

        let header_h = 72.0_f32;
        let reply_h = 72.0_f32;
        let sep_color = ui.visuals().window_stroke().color;

        let header_rect =
            egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + header_h));
        let body_rect = egui::Rect::from_min_max(
            egui::pos2(rect.min.x, rect.min.y + header_h + 1.0),
            egui::pos2(rect.max.x, rect.max.y - reply_h - 1.0),
        );
        let reply_rect =
            egui::Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - reply_h), rect.max);

        // Advance outer cursor
        ui.allocate_rect(rect, egui::Sense::hover());

        // Separator lines
        ui.painter().line_segment(
            [
                egui::pos2(rect.min.x, rect.min.y + header_h),
                egui::pos2(rect.max.x, rect.min.y + header_h),
            ],
            Stroke::new(1.0_f32, sep_color),
        );
        ui.painter().line_segment(
            [
                egui::pos2(rect.min.x, rect.max.y - reply_h),
                egui::pos2(rect.max.x, rect.max.y - reply_h),
            ],
            Stroke::new(1.0_f32, sep_color),
        );

        // Header zone
        let mut header_ui = ui.new_child(egui::UiBuilder::new().max_rect(header_rect));
        render_mail_header_zone(&mut header_ui, &mail);

        // Body zone
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
        ScrollArea::vertical()
            .id_salt("mail_body_scroll")
            .show(&mut body_ui, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.add(
                        egui::Label::new(RichText::new(mail.body).size(13.0))
                            .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                });
                ui.add_space(16.0);
            });

        // Reply zone
        let reply_text = &mut self.reply_text;
        let mut reply_ui = ui.new_child(egui::UiBuilder::new().max_rect(reply_rect));
        render_mail_reply_zone(&mut reply_ui, reply_text);
    }
}

// ---------------------------------------------------------------------------
// Free rendering helpers (no self capture)
// ---------------------------------------------------------------------------

fn render_mail_row(ui: &mut Ui, mail: &Mail, selected: bool) -> bool {
    let row_h = 72.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_h),
        egui::Sense::click(),
    );

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();

        let bg = if selected {
            ui.visuals().selection.bg_fill.gamma_multiply(0.25)
        } else if response.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            egui::Color32::TRANSPARENT
        };
        painter.rect_filled(rect, 4.0, bg);

        let m = 10.0_f32;
        let avatar_r = 16.0_f32;
        let avatar_cx = rect.min.x + m + avatar_r;
        let cy = rect.center().y;
        let avatar_center = egui::pos2(avatar_cx, cy);

        painter.circle_filled(avatar_center, avatar_r, avatar_color(mail.from_name));
        painter.text(
            avatar_center,
            egui::Align2::CENTER_CENTER,
            initials(mail.from_name),
            egui::FontId::proportional(10.0),
            egui::Color32::WHITE,
        );

        let tx = avatar_cx + avatar_r + m;
        let time_x = rect.max.x - m;
        let name_y = rect.min.y + 10.0;
        let subject_y = name_y + 16.0;
        let preview_y = subject_y + 15.0;

        painter.text(
            egui::pos2(tx, name_y),
            egui::Align2::LEFT_TOP,
            mail.from_name,
            egui::FontId::proportional(12.0),
            ui.visuals().text_color(),
        );
        painter.text(
            egui::pos2(time_x, name_y),
            egui::Align2::RIGHT_TOP,
            mail.received,
            egui::FontId::proportional(10.0),
            ui.visuals().weak_text_color(),
        );

        let subject_color = if mail.is_read {
            ui.visuals().weak_text_color()
        } else {
            ui.visuals().text_color()
        };
        painter.text(
            egui::pos2(tx, subject_y),
            egui::Align2::LEFT_TOP,
            truncate(mail.subject, 34),
            egui::FontId::proportional(11.0),
            subject_color,
        );

        painter.text(
            egui::pos2(tx, preview_y),
            egui::Align2::LEFT_TOP,
            truncate(mail.body.lines().next().unwrap_or(""), 38),
            egui::FontId::proportional(10.0),
            ui.visuals().weak_text_color(),
        );

        if !mail.is_read {
            painter.circle_filled(
                egui::pos2(time_x - 5.0, subject_y + 7.0),
                4.0,
                ui.visuals().selection.bg_fill,
            );
        }

        painter.line_segment(
            [
                egui::pos2(rect.min.x + m, rect.max.y),
                egui::pos2(rect.max.x, rect.max.y),
            ],
            Stroke::new(0.5_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
        );
    }

    response.clicked()
}

fn render_mail_header_zone(ui: &mut Ui, mail: &Mail) {
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(mail.subject).strong().size(14.0));
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let ar = 10.0_f32;
                let (av_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ar * 2.0 + 4.0, ar * 2.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .circle_filled(av_rect.center(), ar, avatar_color(mail.from_name));
                ui.painter().text(
                    av_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    initials(mail.from_name),
                    egui::FontId::proportional(7.0),
                    egui::Color32::WHITE,
                );
                ui.label(
                    RichText::new(format!("{} <{}>", mail.from_name, mail.from_email))
                        .size(11.0)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(" · {}", mail.received))
                        .size(10.0)
                        .weak(),
                );
            });
        });
    });
}

fn render_mail_reply_zone(ui: &mut Ui, reply_text: &mut String) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        let text_w = (ui.available_width() - 90.0).max(60.0);
        ui.add_sized(
            [text_w, 50.0],
            egui::TextEdit::multiline(reply_text)
                .hint_text("Reply…")
                .desired_rows(2),
        );
        ui.add_space(6.0);
        if ui.add(MaterialButton::filled("Send")).clicked() {
            reply_text.clear();
        }
    });
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_expanded() {
        let w = DrawerWindow::default();
        assert!(w.drawer_expanded);
    }

    #[test]
    fn default_selects_inbox() {
        let w = DrawerWindow::default();
        assert_eq!(w.selected_idx, 0);
    }

    #[test]
    fn default_no_mail_selected() {
        let w = DrawerWindow::default();
        assert!(w.selected_mail.is_none());
    }

    #[test]
    fn items_count() {
        assert_eq!(ITEMS.len(), 6);
    }

    #[test]
    fn sample_mails_total() {
        assert_eq!(sample_mails().len(), 120);
    }

    #[test]
    fn mails_per_folder_at_least_20() {
        let mails = sample_mails();
        for folder in [
            MailFolder::Inbox,
            MailFolder::Sent,
            MailFolder::Favorites,
            MailFolder::Trash,
            MailFolder::Personal,
            MailFolder::Work,
        ] {
            let count = mails.iter().filter(|m| m.folder == folder).count();
            assert!(count >= 20, "{folder:?} has {count} mails, need >= 20");
        }
    }

    #[test]
    fn inbox_has_unread() {
        let mails = sample_mails();
        let unread = mails
            .iter()
            .filter(|m| m.folder == MailFolder::Inbox && !m.is_read)
            .count();
        assert!(unread > 0, "inbox should have unread mail");
    }

    #[test]
    fn all_folders_have_mail() {
        let mails = sample_mails();
        for folder in [
            MailFolder::Inbox,
            MailFolder::Sent,
            MailFolder::Favorites,
            MailFolder::Trash,
            MailFolder::Personal,
            MailFolder::Work,
        ] {
            assert!(
                mails.iter().any(|m| m.folder == folder),
                "{folder:?} has no mail"
            );
        }
    }

    #[test]
    fn atomic_on_click_updates_selection() {
        let sel = Arc::new(AtomicUsize::new(0));
        let s = sel.clone();
        let cb: Box<dyn Fn() + Send + Sync> = Box::new(move || s.store(2, Ordering::SeqCst));
        cb();
        assert_eq!(sel.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn renders_without_panic() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            ..Default::default()
        };
        ctx.run(input, |ctx| w.show(ctx));
    }

    #[test]
    fn renders_with_mail_selected() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            selected_mail: Some(0),
            ..Default::default()
        };
        ctx.run(input, |ctx| w.show(ctx));
    }

    #[test]
    fn renders_collapsed_full_view() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            drawer_expanded: false,
            ..Default::default()
        };
        ctx.run(input, |ctx| w.show(ctx));
    }

    #[test]
    fn truncate_helper() {
        assert_eq!(truncate("hello world", 5), "hello");
        assert_eq!(truncate("hi", 10), "hi");
    }

    #[test]
    fn initials_helper() {
        assert_eq!(initials("William Smith"), "WS");
        assert_eq!(initials("Alice"), "A");
    }

    #[test]
    fn folder_for_mapping() {
        assert_eq!(folder_for(0), MailFolder::Inbox);
        assert_eq!(folder_for(1), MailFolder::Sent);
        assert_eq!(folder_for(2), MailFolder::Favorites);
        assert_eq!(folder_for(3), MailFolder::Trash);
        assert_eq!(folder_for(4), MailFolder::Personal);
        assert_eq!(folder_for(5), MailFolder::Work);
    }
}
