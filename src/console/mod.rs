mod inspire;
mod publish_scheduled_posts;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(publish_scheduled_posts::publish_scheduled_posts)
        .every_minute();
}
