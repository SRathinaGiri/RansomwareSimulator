pub const LESSONS: &[(&str, &[(&str, &str)])] = &[
    ("Preventive controls", &[
        ("Email attachment filtering", "Quarantine suspicious attachment types and inspect inbound files."),
        ("Security awareness training", "Practise verifying unexpected requests and reporting suspicious messages."),
        ("Application allowlisting", "Permit approved applications and scripts on managed endpoints."),
        ("Multi-factor authentication", "Require additional verification, especially for remote and privileged access."),
        ("Least privilege access", "Give staff and services only the access needed for their work."),
        ("Operating system and software patching", "Track updates and prioritise exposed or actively exploited systems."),
        ("Network segmentation", "Separate workstations, servers and backup systems to limit spread."),
    ]),
    ("Detective controls", &[
        ("Endpoint Detection and Response (EDR)", "Monitor endpoint behaviour and triage suspicious activity."),
        ("Security event monitoring", "Collect and correlate identity, endpoint and server logs."),
        ("Unusual file activity monitoring", "Alert on unexpected bursts of renames or writes."),
        ("Intrusion detection", "Watch network traffic and host activity for signs of compromise."),
        ("Incident alert mechanisms", "Route actionable alerts to named responders and test escalation paths."),
    ]),
    ("Corrective controls", &[
        ("Offline and immutable backups", "Keep recoverable copies isolated or protected against changes."),
        ("Disaster recovery plans", "Define recovery priorities, dependencies and restoration targets."),
        ("Incident response procedures", "Assign responsibility for containment, investigation and communications."),
        ("Periodic restoration testing", "Restore representative data and confirm that applications can use it."),
        ("Business continuity planning", "Plan how critical services and statutory deadlines will be managed during disruption."),
    ]),
];
