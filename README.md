<h1 align="center">Titan FTP Server Enterprise - Managed Secure FTP Server on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat" alt="Release v1.0"></p>
​
<p align="center"><i>Titan FTP Server Enterprise, Windows FTP server, encrypted file transfer, user account management, SFTP hosting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Titan FTP Server Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Get Started on Windows</h2>

<p align="center">
  <a href="https://alexandernet8891.github.io/titan-ftp-server-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network administrator at a small manufacturing firm has run Titan FTP Server Enterprise for six years, hosting encrypted transfer accounts for suppliers and internal teams who move CAD files, order sheets, and shipping manifests daily.

## Opening question

> Q: What does Titan FTP Server Enterprise look like on a normal working day?

The admin checks the session log first thing each morning, watching active SFTP connections and quota warnings. Most days the work is account maintenance: adding a supplier login, adjusting a home directory path, or extending a quota, then confirming the daily transfer summaries came through without errors.

## On the workflow

> Q: How do you set up a new supplier's transfer access?

I start with the User Accounts panel, create a virtual account bound to a home directory, then assign permissions and a disk quota. The site settings let me lock that account to SFTP only, which takes one checkbox. A supplier gets their credentials the same hour.

> Q: What do you check mid-day when transfers are reported slow?
​
I open the running sessions view and look at who is connected and what they are pulling. Usually someone is dragging a large archive over the public link. The bandwidth throttle rules per user fix that, and the session log confirms the cap is actually applying.

> Q: How do you wrap up a delivery at end of day?

I pull the activity log for the last eight hours, export it to CSV for our records, and confirm each supplier picked up their files. If a transfer failed, I recheck the account's quota and permissions before logging off.

## Hot takes

| Topic | Hot take |
|---|---|
| SFTP | Non-negotiable, plain FTP is legacy |
| Quotas | Best kept at defaults until someone abuses them |
| Per-user throttling | Worth learning early |
| Anonymous access | Overrated, never open it |
| Activity logs | Export daily, do not trust memory |

## Closing question
​
> Q: What would you tell someone starting with Titan FTP Server Enterprise today?

Adopt per-user quotas in week one. Set a sane default quota on every new account before you hand out credentials, because retrofitting a quota after a supplier has filled the disk is an awkward conversation with management.

## Notes

Titan FTP Server Enterprise is a product of South River Technologies. All names and scenarios here are fictional. Features and interface details may differ between versions, so check the vendor documentation for your build.

<!-- m:d5c5a0a733 -->
