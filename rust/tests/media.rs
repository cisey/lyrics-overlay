use lyrics_overlay_core::{controller::Controller,media::{corrected_position,duration_seconds,MediaEvent,MediaSnapshot},lyrics::Line,state::{Action,Song}};
use std::time::{Duration,Instant};

fn snapshot(title:&str,position:f64,playing:bool,now:Instant)->MediaSnapshot{
    MediaSnapshot{session_id:"player".into(),song:Song{title:title.into(),artist:"Artist".into(),duration:200.0},position,playing,sampled_at:now}
}

#[test]
fn timeline_correction_and_limits(){
    let stamp=133_000_000_000_000_000;
    assert_eq!(duration_seconds(0,2_000_000_000),200.0);
    assert_eq!(duration_seconds(100,0),0.0);
    assert_eq!(corrected_position(100_000_000,stamp,stamp+20_000_000,200.0,true),12.0);
    assert_eq!(corrected_position(100_000_000,stamp,stamp+20_000_000,200.0,false),10.0);
    assert_eq!(corrected_position(100_000_000,0,stamp,200.0,true),10.0);
    assert_eq!(corrected_position(3_000_000_000,stamp,stamp,200.0,false),205.0);
}

#[test]
fn media_updates_pause_seek_switch_and_disconnect(){
    let now=Instant::now();
    let mut c=Controller::default();
    let first=c.observe(MediaEvent::Session(snapshot("One",10.0,true,now)));
    let Action::Search(request)=first else{panic!("expected search");};
    assert_eq!(c.position(now+Duration::from_secs(1)),11.0);
    assert_eq!(c.position(now+Duration::from_secs(100)),13.0);
    assert_eq!(c.observe(MediaEvent::Session(snapshot("One",50.0,false,now))),Action::None);
    assert_eq!(c.position(now+Duration::from_secs(1)),50.0);
    assert!(matches!(c.observe(MediaEvent::Session(snapshot("Two",0.0,true,now))),Action::Search(_)));
    assert_eq!(c.search.complete(&request,&[],"stale"),Action::None);
    c.observe(MediaEvent::NoSession);
    assert!(c.search.song.is_none());
    assert!(c.search.lines.is_empty());
    assert!(c.media.is_none());
}

#[test]
fn manual_and_click_sync(){
    let now=Instant::now();
    let mut c=Controller::default();
    assert!(matches!(c.manual("Manual Song".into()),Action::Search(_)));
    assert_eq!(c.observe(MediaEvent::NoSession),Action::None);
    assert_eq!(c.search.manual.as_deref(),Some("Manual Song"));
    c.observe(MediaEvent::Session(snapshot("Song",10.0,false,now)));
    c.search.lines=vec![Line{time:5.0,text:"A".into()},Line{time:12.0,text:"B".into()}];
    assert_eq!(c.active_line(now),0);
    c.sync_line(1,now);
    assert!((c.search.offset-2.3).abs()<1e-9);
    assert_eq!(c.active_line(now),1);
    assert_eq!(c.settings.saved_offset("Song","Artist"),2.3);
}
