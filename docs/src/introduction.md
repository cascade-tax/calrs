# Cascade Calendar

**Self-hosted scheduling, built in Rust.**

Cascade Calendar is Cascade's maintained version of the open-source `calrs` scheduling platform. These pages call the software calrs, the name its binary, configuration and settings keep. What Cascade changes is listed in [CASCADE.md](https://github.com/cascade-tax/calrs/blob/cascade-main/CASCADE.md).

Connect your calendars, define when people can book you, and share a link. calrs runs on your infrastructure with SQLite, a Rust executable and its HTML templates. It needs neither Node.js nor a separate database server.

This book describes Cascade Calendar on **calrs 2**. Installations coming from 1.x should read [Upgrading to v2](./upgrading.md).

## Start here

- [Getting started](./getting-started.md): install, connect a calendar and make a first booking.
- [Features in v2](./features.md): the feature map, with links to setup and usage guides.
- [Dashboard and profile](./dashboard.md): your agenda, bookings, shareable links and personal settings.
- [Deployment](./deployment.md): containers, systemd, reverse proxies, configuration and backups.

## How it works

1. Connect CalDAV, Google Calendar, Microsoft 365 / Outlook, on-premises Exchange, or a published calendar feed.
2. Choose which calendars block your time and where confirmed bookings should be written.
3. Create a personal or team event type with working hours, timezone, duration and booking rules.
4. Share its booking link, generate an invitation, or embed it in your website.
5. Guests choose a time and complete your booking form. You can confirm automatically or approve each request.
6. calrs blocks the time, writes to the configured calendars and sends notifications through your configured email or SMS service.

Calendars and notifications are optional: calrs can schedule against its own bookings and provide an `.ics` download without SMTP. Connecting your calendars is how it also avoids conflicts with meetings made elsewhere.

## Built for individuals and teams

Personal meetings, round-robin teams, collective meetings and ad-hoc groups use the same booking flow. Public, internal and private visibility control how meetings are found and shared. Shared resources can reserve a room or lab alongside the people attending.

The interface and notifications support English, French, Spanish, Polish, German, Italian, Estonian, Brazilian Portuguese, Dutch and Russian, with a formal German option. Hosts set their own language and timezone; guests can view times in theirs.

See [Features in v2](./features.md) for the complete list.
