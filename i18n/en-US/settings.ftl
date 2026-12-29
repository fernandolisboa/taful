# Settings (spec §15.1).

settings-language = Language
settings-language-pt = Português (Brasil)
settings-language-en = English (US)
settings-retention = Review retention
settings-retention-body = How likely you should be to remember an item when it comes due. Higher means more reviews.
settings-retention-value = { $pct }%
settings-optimizer = Review intervals
settings-optimizer-body = The app can fit the intervals to your memory, from your review history. It takes a few seconds.
settings-optimizer-count = Reviews logged: { $count }
settings-optimizer-locked = Available from { $need } reviews ({ $remaining ->
    [1] 1 to go
   *[other] { $left } to go
}).
settings-optimizer-custom = In use: intervals fitted to your memory.
settings-optimizer-default = In use: default intervals.
settings-optimizer-run = Fit
settings-optimizer-running = Fitting…
settings-optimizer-reset = Reset to defaults
settings-optimizer-done = Intervals fitted. They apply from your next reviews.
settings-optimizer-reset-done = The default intervals are back.
settings-optimizer-nothing = Not enough history to fit yet: most items were reviewed only once. The current intervals stay in use.
settings-optimizer-failed = The intervals could not be changed. The current ones stay in use. Check that the disk has free space and try again.
settings-optimizer-unread = Your review history could not be read. Close and reopen { -product } and try again.
settings-backups = Backups
settings-backups-body = A copy every 24 hours of use and on exit (at most once an hour). The last 7 days and 4 weeks are kept.
settings-backup-folder = Folder: { $path }
settings-backup-none = No backup folder.
settings-backup-last = Last backup: { $when }
settings-backup-never = No backup yet.
settings-backup-now = Back up now
settings-backup-change = Change folder…
settings-export = Export…
settings-import = Import…
settings-import-confirm = Replace all your data with the selected file? A backup of the current data is taken first.
settings-import-yes = Replace
settings-cancel = Cancel
settings-done = Done: { $path }
settings-failed-backup = The backup was not made. Check that the backup folder still exists and the disk has free space, or pick another folder.
settings-failed-backup-folder = The backup folder did not change: the choice could not be saved. Check that the disk has free space and try again.
settings-failed-export = Your data was not exported. Check that the disk has free space, or pick another folder.
settings-failed-import-backup = Nothing was imported: the backup of your current data, made before importing, failed. Check that the backup folder still exists and the disk has free space, or pick another folder.
settings-failed-import = That file could not be imported. Check that it is still there and the disk has free space, and try again.
settings-failed-import-other = That file does not hold { -product } data, and nothing was replaced. Pick a backup or a file the app exported.
settings-failed-import-newer = That file is from a newer version of { -product }, and nothing was replaced. Update the app and import it again.
settings-failed-library = That folder cannot be used: it does not hold a complete postflop library. The library in use did not change. Pick another folder.
settings-grading = How grades are given
settings-grading-body = The most EV a decision can lose and still be correct, an inaccuracy or a mistake, in this order. Beyond that it is a blunder. These limits are fixed.
settings-grading-abs = In big blinds: { $values }
settings-grading-rel = In % of the pot: { $values }

settings-theme = Theme
settings-style = Visual style
settings-style-theme-note = The { $style } style has its own colors. Themes apply to the Classic style; your theme choice is kept.
style-classic = Classic
style-salao = Salão
style-cockpit = Cockpit
style-baralho = Baralho
settings-style-current = In use
style-salao-about = A casino table: felt, gold and serif type.
style-cockpit-about = Panels and numbers, all in view at once.
style-baralho-about = Light and colorful, like a playing card.
style-classic-about = The original look. The only one that changes theme.
theme-default = Petrol (default)
theme-midnight = Midnight
theme-daylight = Daylight
settings-layout = Table layout
settings-layout-body = Where the table screen puts its panels. The table grows to fill its space. To move or resize panels, use Edit layout on the table screen.
layout-default = Panel on the right
layout-panel-left = Panel on the left
layout-wide-panel = Wide panel
layout-cockpit = Default
settings-layout-save = Save a copy
settings-layout-reset = Back to default
settings-layout-delete = Delete this copy
settings-layout-copy-name = My layout { $n }
settings-library = Postflop library
settings-library-body = The solved postflop spots. Without them, postflop spots and hands past the flop are off.
settings-library-folder = Folder: { $path }
settings-library-ok = Installed: { $count ->
    [1] 1 postflop situation.
   *[other] { $count } postflop situations.
}
settings-library-missing = The library is not in this folder. Pick the right folder.
settings-library-change = Change folder…

# Animations (#59).
settings-animations = Animations
settings-animations-body = Screen fades, cards being dealt and chips moving to the pot. Reduced keeps only the fades.
settings-animations-on = On
settings-animations-reduced = Reduced
settings-animations-off = Off
settings-animation-speed = Animation speed
settings-animation-speed-body = How fast the animations run and the table replays the action up to your turn.
settings-animation-speed-body-off = With animations off, this only sets the pace of the table replay up to your turn.
settings-animation-speed-slow = Slow
settings-animation-speed-normal = Normal
settings-animation-speed-fast = Fast
settings-animation-speed-very-fast = Very fast

# Tabs (D18).
settings-tab-general = General
settings-tab-appearance = Appearance
settings-tab-study = Study
settings-tab-data = Data
settings-tab-updates = Updates

# Updates (D18).
update-title = Version
update-installed = Installed version: { $version }
update-status-idle = Not checked yet this session.
update-status-checking = Checking for updates…
update-status-up-to-date = You are on the latest version.
update-status-available = New version available: { $version }
update-status-downloading = Downloading version { $version }… { $pct }%
update-status-ready = Version { $version } is ready to install.
update-failed-check = Could not check for updates. Check your internet connection and try again.
update-failed-download = The download did not finish. Check your connection and the free disk space, and try again.
update-failed-damaged = The downloaded file arrived damaged and was deleted. Check for updates and download it again.
update-failed-install = The installer did not open. Check for updates and download it again, or install from the All versions page.
update-check-now = Check now
update-download = Download
update-install-now = Restart and update
update-notes = What's new
update-skip = Skip this version
update-all-versions = All versions
update-on-exit = It installs by itself when you close { -product }.
update-automatic = Automatic
update-auto-check = Check automatically
update-auto-check-body = When { -product } opens and every 6 hours while it stays open.
update-auto-download = Download automatically
update-auto-download-body = Downloads a new version in the background as soon as it shows up.
update-auto-install = Install on close
update-auto-install-body = When you close { -product }, the downloaded version installs quietly. Next time you open it, it is up to date.
update-channel = Channel
update-channel-body = Which versions you want to get.
update-channel-stable = Stable
update-channel-beta = Beta
update-channel-alpha = Alpha
update-channel-stable-body = Final versions only.
update-channel-beta-body = Nearly finished test versions, plus stable ones.
update-channel-alpha-body = Every change as soon as it is ready. Arrives first, but may have bugs.
update-mode = Notifications
update-mode-notify = Notify
update-mode-silent = Silent
update-mode-notify-body = A card in the corner tells you when a new version shows up and when it is ready.
update-mode-silent-body = No card: whatever is automatic happens without a word. You see the state here and on the tray icon.
settings-study-mode = How lessons open
settings-study-mode-body = The same choice sits behind the gear on the lessons screen.
settings-study-level-body = Every level up to it is open, with no test. The same choice sits behind the gear on the Lessons screen.

# Error log.
settings-log = Error log
settings-log-body = When something fails, the details go here. The log has a size limit and holds only error messages and folder paths, never your hands or answers.
settings-log-folder = Folder: { $path }
settings-log-open = Open folder
