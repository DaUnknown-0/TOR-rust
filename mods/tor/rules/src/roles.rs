//! The roles: what they start a round with, their pictures and what only they do. After TheOtherRoles.cs, class by class.
#![allow(non_snake_case)]

il2::own_fn! { pub fn clearAndReloadRoles = call tor::TheOtherRoles::M_clearAndReloadRoles; () {
    use crate::prelude::*;
    Jester::clearAndReload(); Mayor::clearAndReload(); Portalmaker::clearAndReload(); Engineer::clearAndReload(); Sheriff::clearAndReload(); Deputy::clearAndReload(); Lighter::clearAndReload();
    Godfather::clearAndReload(); Mafioso::clearAndReload(); Janitor::clearAndReload(); Detective::clearAndReload(); TimeMaster::clearAndReload(); Medic::clearAndReload(); Shifter::clearAndReload();
    Swapper::clearAndReload(); Lovers::clearAndReload(); Seer::clearAndReload(); Morphling::clearAndReload(); Camouflager::clearAndReload(); Hacker::clearAndReload(); Tracker::clearAndReload();
    Vampire::clearAndReload(); Snitch::clearAndReload(); Jackal::clearAndReload(); Sidekick::clearAndReload(); Eraser::clearAndReload(); Spy::clearAndReload(); Trickster::clearAndReload();
    Cleaner::clearAndReload(); Warlock::clearAndReload(); SecurityGuard::clearAndReload(); Arsonist::clearAndReload(); BountyHunter::clearAndReload(); Vulture::clearAndReload(); Medium::clearAndReload();
    Lawyer::clearAndReload(true); Pursuer::clearAndReload(); Witch::clearAndReload(); Ninja::clearAndReload(); Thief::clearAndReload(); Trapper::clearAndReload(); Bomber::clearAndReload();
    Yoyo::clearAndReload(); Bait::clearAndReload(); Bloody::clearAndReload(); AntiTeleport::clearAndReload(); Tiebreaker::clearAndReload(); Sunglasses::clearAndReload(); Mini::clearAndReload();
    Vip::clearAndReload(); Invert::clearAndReload(); Chameleon::clearAndReload(); Armored::clearAndReload();
    // Gamemodes
    HandleGuesser::clearAndReload();
    HideNSeek::clearAndReload();
    PropHunt::clearAndReload();
} }

pub mod Jester {
    use crate::prelude::*;
    use tor::TheOtherRoles_Jester as Net;
    pub use d::Jester::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        jester.clear();
        triggerJesterWin.set(false);
        canCallEmergency.set(o::jesterCanCallEmergency.on());
        hasImpostorVision.set(o::jesterHasImpostorVision.on());
    } }
}

pub mod Portalmaker {
    use crate::prelude::*;
    use tor::TheOtherRoles_Portalmaker as Net;
    pub use d::Portalmaker::*;
    picture! { getPlacePortalButtonSprite = Net::M_getPlacePortalButtonSprite, placePortalButtonSprite, "PlacePortalButton.png", 115.0 }
    picture! { getUsePortalButtonSprite = Net::M_getUsePortalButtonSprite, usePortalButtonSprite, "UsePortalButton.png", 115.0 }
    own_fn! { pub fn getUsePortalSpecialButtonSprite = call Net::M_getUsePortalSpecialButtonSprite; (first: bool) -> Sprite {
        let (at, file) = if first { (&usePortalSpecialButtonSprite1, "UsePortalSpecialButton1.png") } else { (&usePortalSpecialButtonSprite2, "UsePortalSpecialButton2.png") };
        if !at.get().alive() { at.set(crate::pictures::load(file, 115.0)); }
        at.get()
    } }
    own_fn! { pub fn getLogSprite = call Net::M_getLogSprite; () -> Sprite {
        if !logSprite.get().alive() { logSprite.set(use_picture(ImageNames::DoorLogsButton)); }
        logSprite.get()
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        portalmaker.clear();
        cooldown.set(o::portalmakerCooldown.float());
        usePortalCooldown.set(o::portalmakerUsePortalCooldown.float());
        logOnlyHasColors.set(o::portalmakerLogOnlyColorType.on());
        logShowsTime.set(o::portalmakerLogHasTime.on());
        canPortalFromAnywhere.set(o::portalmakerCanPortalFromAnywhere.on());
    } }
}

pub mod Mayor {
    use crate::prelude::*;
    use tor::TheOtherRoles_Mayor as Net;
    pub use d::Mayor::*;
    picture! { getMeetingSprite = Net::M_getMeetingSprite, emergencySprite, "EmergencyButton.png", 550.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        mayor.clear();
        emergency.clear();
        emergencySprite.clear();
        remoteMeetingsLeft.set(round(o::mayorMaxRemoteMeetings.float()));
        canSeeVoteColors.set(o::mayorCanSeeVoteColors.on());
        tasksNeededToSeeVoteColors.set(o::mayorTasksNeededToSeeVoteColors.float() as i32);
        meetingButton.set(o::mayorMeetingButton.on());
        mayorChooseSingleVote.set(o::mayorChooseSingleVote.pick());
        voteTwice.set(true);
    } }
}

pub mod Engineer {
    use crate::prelude::*;
    use tor::TheOtherRoles_Engineer as Net;
    pub use d::Engineer::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "RepairButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        engineer.clear();
        remainingFixes.set(round(o::engineerNumberOfFixes.float()));
        highlightForImpostors.set(o::engineerHighlightForImpostors.on());
        highlightForTeamJackal.set(o::engineerHighlightForTeamJackal.on());
    } }
}

pub mod Godfather {
    use crate::prelude::*;
    use tor::TheOtherRoles_Godfather as Net;
    pub use d::Godfather::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        godfather.clear();
    } }
}

pub mod Mafioso {
    use crate::prelude::*;
    use tor::TheOtherRoles_Mafioso as Net;
    pub use d::Mafioso::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        mafioso.clear();
    } }
}

pub mod Janitor {
    use crate::prelude::*;
    use tor::TheOtherRoles_Janitor as Net;
    pub use d::Janitor::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "CleanButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        janitor.clear();
        cooldown.set(o::janitorCooldown.float());
    } }
}

pub mod Sheriff {
    use crate::prelude::*;
    use tor::TheOtherRoles_Sheriff as Net;
    pub use d::Sheriff::*;
    own_fn! { pub fn replaceCurrentSheriff = call Net::M_replaceCurrentSheriff; (deputy: PlayerControl) {
        if !formerSheriff.get().alive() { formerSheriff.set(sheriff.get()); }
        sheriff.set(deputy);
        currentTarget.clear();
        cooldown.set(o::sheriffCooldown.float());
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        sheriff.clear();
        currentTarget.clear();
        formerDeputy.clear();
        formerSheriff.clear();
        cooldown.set(o::sheriffCooldown.float());
        canKillNeutrals.set(o::sheriffCanKillNeutrals.on());
        spyCanDieToSheriff.set(o::spyCanDieToSheriff.on());
    } }
}

pub mod Deputy {
    use crate::prelude::*;
    use tor::TheOtherRoles_Deputy as Net;
    pub use d::Deputy::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "DeputyHandcuffButton.png", 115.0 }
    picture! { getHandcuffedButtonSprite = Net::M_getHandcuffedButtonSprite, handcuffedSprite, "DeputyHandcuffed.png", 115.0 }
    own_fn! { pub fn setHandcuffedKnows = call Net::M_setHandcuffedKnows; (active: bool, playerId: u8) {
        let playerId = if playerId == u8::MAX { me().PlayerId() } else { playerId };
        if active && is_me(playerId) { tell_ghosts(RPCProcedure_GhostInfoTypes::HandcuffNoticed, |_| {}); }
        if active {
            if handcuffedKnows.get().has(&playerId) { panic!("An item with the same key has already been added. Key: {playerId}"); }
            handcuffedKnows.get().set(&playerId, &handcuffDuration.get());
            while handcuffedPlayers.get().remove(&playerId) {}
        }
        if is_me(playerId) {
            HudManagerStartPatch::setAllButtonsHandcuffedStatus(active, false);
            sound("deputyHandcuff");
        }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        deputy.clear();
        currentTarget.clear();
        handcuffedPlayers.set(new());
        handcuffedKnows.set(new());
        HudManagerStartPatch::setAllButtonsHandcuffedStatus(false, true);
        promotesToSheriff.set(o::deputyGetsPromoted.pick());
        remainingHandcuffs.set(o::deputyNumberOfHandcuffs.float());
        handcuffCooldown.set(o::deputyHandcuffCooldown.float());
        keepsHandcuffsOnPromotion.set(o::deputyKeepsHandcuffs.on());
        handcuffDuration.set(o::deputyHandcuffDuration.float());
        knowsSheriff.set(o::deputyKnowsSheriff.on());
    } }
}

pub mod Lighter {
    use crate::prelude::*;
    use tor::TheOtherRoles_Lighter as Net;
    pub use d::Lighter::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        lighter.clear();
        flashlightWidth.set(o::lighterFlashlightWidth.float());
        lighterModeLightsOnVision.set(o::lighterModeLightsOnVision.float());
        lighterModeLightsOffVision.set(o::lighterModeLightsOffVision.float());
    } }
}

pub mod Detective {
    use crate::prelude::*;
    use tor::TheOtherRoles_Detective as Net;
    pub use d::Detective::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        detective.clear();
        anonymousFootprints.set(o::detectiveAnonymousFootprints.on());
        footprintIntervall.set(o::detectiveFootprintIntervall.float());
        footprintDuration.set(o::detectiveFootprintDuration.float());
        reportNameDuration.set(o::detectiveReportNameDuration.float());
        reportColorDuration.set(o::detectiveReportColorDuration.float());
        timer.set(6.2);
    } }
}

pub mod TimeMaster {
    use crate::prelude::*;
    use tor::TimeMaster as Net;
    pub use d::TimeMaster::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "TimeShieldButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        timeMaster.clear();
        isRewinding.set(false);
        shieldActive.set(false);
        rewindTime.set(o::timeMasterRewindTime.float());
        shieldDuration.set(o::timeMasterShieldDuration.float());
        cooldown.set(o::timeMasterCooldown.float());
    } }
}

pub mod Medic {
    use crate::prelude::*;
    use tor::Medic as Net;
    pub use d::Medic::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "ShieldButton.png", 115.0 }
    own_fn! { pub fn shieldVisible = call Net::M_shieldVisible; (target: PlayerControl) -> bool {
        use d::Morphling::{morphTarget, morphTimer, morphling};
        let (me, kept, doctor) = (me(), shielded.get(), medic.get());
        let morphed = target == morphling.get() && morphTarget.get().alive() && morphTimer.get() > 0.0;
        if !kept.alive() || !(target == kept && !morphed || morphed && morphTarget.get() == kept) { return false; }
        let shown = showShielded.get() == 0 || Helpers::shouldShowGhostInfo() || showShielded.get() == 1 && (me == kept || me == doctor) || showShielded.get() == 2 && me == doctor;
        shown && (meetingAfterShielding.get() || !showShieldAfterMeeting.get() || me == doctor || Helpers::shouldShowGhostInfo())
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        medic.clear();
        shielded.clear();
        futureShielded.clear();
        currentTarget.clear();
        usedShield.set(false);
        showShielded.set(o::medicShowShielded.pick());
        showAttemptToShielded.set(o::medicShowAttemptToShielded.on());
        showAttemptToMedic.set(o::medicShowAttemptToMedic.on());
        setShieldAfterMeeting.set(o::medicSetOrShowShieldAfterMeeting.pick() == 2);
        showShieldAfterMeeting.set(o::medicSetOrShowShieldAfterMeeting.pick() == 1);
        meetingAfterShielding.set(false);
    } }
}

pub mod Swapper {
    use crate::prelude::*;
    use tor::Swapper as Net;
    pub use d::Swapper::*;
    picture! { getCheckSprite = Net::M_getCheckSprite, spriteCheck, "SwapperCheck.png", 150.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        swapper.clear();
        playerId1.set(u8::MAX);
        playerId2.set(u8::MAX);
        canCallEmergency.set(o::swapperCanCallEmergency.on());
        canOnlySwapOthers.set(o::swapperCanOnlySwapOthers.on());
        charges.set(round(o::swapperSwapsNumber.float()));
        rechargeTasksNumber.set(round(o::swapperRechargeTasksNumber.float()) as f32);
        rechargedTasks.set(round(o::swapperRechargeTasksNumber.float()) as f32);
    } }
}

pub mod Lovers {
    use crate::prelude::*;
    use tor::Lovers as Net;
    pub use d::Lovers::*;
    own_fn! { pub fn existing = call Net::M_existing; () -> bool {
        lover1.get().alive() && lover2.get().alive() && !lover1.get().Data().Disconnected() && !lover2.get().Data().Disconnected()
    } }
    own_fn! { pub fn existingAndAlive = call Net::M_existingAndAlive; () -> bool {
        existing() && !lover1.get().Data().IsDead() && !lover2.get().Data().IsDead() && !notAckedExiledIsLover.get()
    } }
    own_fn! { pub fn otherLover = call Net::M_otherLover; (oneLover: PlayerControl) -> PlayerControl {
        if !existingAndAlive() { return PlayerControl::NULL; }
        if oneLover == lover1.get() { lover2.get() } else if oneLover == lover2.get() { lover1.get() } else { PlayerControl::NULL }
    } }
    own_fn! { pub fn existingWithKiller = call Net::M_existingWithKiller; () -> bool {
        let (a, b, jackal, sidekick) = (lover1.get(), lover2.get(), d::Jackal::jackal.get(), d::Sidekick::sidekick.get());
        existing() && (a == jackal || b == jackal || a == sidekick || b == sidekick || a.Data().Role().IsImpostor() || b.Data().Role().IsImpostor())
    } }
    own_fn! { pub fn hasAliveKillingLover = call Net::M_hasAliveKillingLover; (player: PlayerControl) -> bool {
        existingAndAlive() && existingWithKiller() && player.alive() && (player == lover1.get() || player == lover2.get())
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        lover1.clear();
        lover2.clear();
        notAckedExiledIsLover.set(false);
        bothDie.set(o::modifierLoverBothDie.on());
        enableChat.set(o::modifierLoverEnableChat.on());
    } }
    own_fn! { pub fn getPartner = call Net::M_getPartner; (player: PlayerControl) -> PlayerControl {
        if !player.alive() { return PlayerControl::NULL; }
        if lover1.get() == player { lover2.get() } else if lover2.get() == player { lover1.get() } else { PlayerControl::NULL }
    } }
}

pub mod Seer {
    use crate::prelude::*;
    use tor::Seer as Net;
    pub use d::Seer::*;
    picture! { getSoulSprite = Net::M_getSoulSprite, soulSprite, "Soul.png", 500.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        seer.clear();
        deadBodyPositions.set(new());
        limitSoulDuration.set(o::seerLimitSoulDuration.on());
        soulDuration.set(o::seerSoulDuration.float());
        mode.set(o::seerMode.pick());
    } }
}

pub mod Morphling {
    use crate::prelude::*;
    use tor::Morphling as Net;
    pub use d::Morphling::*;
    own_fn! { pub fn resetMorph = call Net::M_resetMorph; () {
        morphTarget.clear();
        morphTimer.set(0.0);
        if morphling.get().alive() { Helpers::setDefaultLook(morphling.get(), true); }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        resetMorph();
        morphling.clear();
        currentTarget.clear();
        sampledTarget.clear();
        morphTarget.clear();
        morphTimer.set(0.0);
        cooldown.set(o::morphlingCooldown.float());
        duration.set(o::morphlingDuration.float());
    } }
    picture! { getSampleSprite = Net::M_getSampleSprite, sampleSprite, "SampleButton.png", 115.0 }
    picture! { getMorphSprite = Net::M_getMorphSprite, morphSprite, "MorphButton.png", 115.0 }
}

pub mod Camouflager {
    use crate::prelude::*;
    use tor::Camouflager as Net;
    pub use d::Camouflager::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "CamoButton.png", 115.0 }
    own_fn! { pub fn resetCamouflage = call Net::M_resetCamouflage; () {
        camouflageTimer.set(0.0);
        for p in players() {
            if p == d::Ninja::ninja.get() && d::Ninja::isInvisble.get() { continue; }
            Helpers::setDefaultLook(p, true);
        }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        resetCamouflage();
        camouflager.clear();
        camouflageTimer.set(0.0);
        cooldown.set(o::camouflagerCooldown.float());
        duration.set(o::camouflagerDuration.float());
    } }
}

pub mod Hacker {
    use crate::prelude::*;
    use tor::Hacker as Net;
    pub use d::Hacker::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "HackerButton.png", 115.0 }
    own_fn! { pub fn getVitalsSprite = call Net::M_getVitalsSprite; () -> Sprite {
        if !vitalsSprite.get().alive() { vitalsSprite.set(use_picture(ImageNames::VitalsButton)); }
        vitalsSprite.get()
    } }
    own_fn! { pub fn getLogSprite = call Net::M_getLogSprite; () -> Sprite {
        if !logSprite.get().alive() { logSprite.set(use_picture(ImageNames::DoorLogsButton)); }
        logSprite.get()
    } }
    own_fn! { pub fn getAdminSprite = call Net::M_getAdminSprite; () -> Sprite {
        let map = GameOptionsManager::Instance().currentNormalGameOptions().MapId();
        let name = if Helpers::isSkeld() || map == 3 { ImageNames::AdminMapButton } else if Helpers::isMira() { ImageNames::MIRAAdminButton } else if Helpers::isAirship() { ImageNames::AirshipAdminButton }
            else if Helpers::isFungle() { ImageNames::AdminMapButton } else { ImageNames::PolusAdminButton };
        adminSprite.set(use_picture(name));
        adminSprite.get()
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        hacker.clear();
        vitals.clear();
        doorLog.clear();
        hackerTimer.set(0.0);
        adminSprite.clear();
        cooldown.set(o::hackerCooldown.float());
        duration.set(o::hackerHackeringDuration.float());
        onlyColorType.set(o::hackerOnlyColorType.on());
        toolsNumber.set(o::hackerToolsNumber.float());
        rechargeTasksNumber.set(round(o::hackerRechargeTasksNumber.float()));
        rechargedTasks.set(round(o::hackerRechargeTasksNumber.float()));
        chargesVitals.set(round(o::hackerToolsNumber.float()) / 2);
        chargesAdminTable.set(round(o::hackerToolsNumber.float()) / 2);
        cantMove.set(o::hackerNoMove.on());
    } }
}

pub mod Tracker {
    use crate::prelude::*;
    use tor::Tracker as Net;
    pub use d::Tracker::*;
    picture! { getTrackCorpsesButtonSprite = Net::M_getTrackCorpsesButtonSprite, trackCorpsesButtonSprite, "PathfindButton.png", 115.0 }
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "TrackerButton.png", 115.0 }
    own_fn! { pub fn resetTracked = call Net::M_resetTracked; () {
        currentTarget.clear();
        tracked.clear();
        usedTracker.set(false);
        destroy_arrow(&arrow.get());
        arrow.set(Arrow::new(Color::new(0.0, 0.0, 1.0, 1.0)));
        let shown = ArrowBody::of(&arrow.get()).arrow.get();
        if shown.alive() { shown.SetActive(false); }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        tracker.clear();
        resetTracked();
        timeUntilUpdate.set(0.0);
        updateIntervall.set(o::trackerUpdateIntervall.float());
        resetTargetAfterMeeting.set(o::trackerResetTargetAfterMeeting.on());
        for a in localArrows.get().to_vec() { destroy_arrow(&a); }
        deadBodyPositions.set(new());
        corpsesTrackingTimer.set(0.0);
        corpsesTrackingCooldown.set(o::trackerCorpsesTrackingCooldown.float());
        corpsesTrackingDuration.set(o::trackerCorpsesTrackingDuration.float());
        canTrackCorpses.set(o::trackerCanTrackCorpses.on());
        trackingMode.set(o::trackerTrackingMethod.pick());
        if DangerMeterParent.get().alive() {
            destroy(Meter.get().gameObject());
            destroy(DangerMeterParent.get());
        }
    } }
}

pub mod Vampire {
    use crate::prelude::*;
    use tor::Vampire as Net;
    pub use d::Vampire::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "VampireButton.png", 115.0 }
    picture! { getGarlicButtonSprite = Net::M_getGarlicButtonSprite, garlicButtonSprite, "GarlicButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        vampire.clear();
        bitten.clear();
        targetNearGarlic.set(false);
        localPlacedGarlic.set(false);
        currentTarget.clear();
        garlicsActive.set(o::vampireSpawnRate.pick() > 0);
        delay.set(o::vampireKillDelay.float());
        cooldown.set(o::vampireCooldown.float());
        canKillNearGarlics.set(o::vampireCanKillNearGarlics.on());
    } }
}

pub mod Snitch {
    use crate::prelude::*;
    use tor::Snitch as Net;
    pub use d::Snitch::*;
    use d::Snitch::text;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        taskCountForReveal.set(round(o::snitchLeftTasksForReveal.float()));
        snitch.clear();
        isRevealed.set(false);
        playerRoomMap.set(new());
        destroy(text.get());
        text.clear();
        needsUpdate.set(true);
        mode.set(Snitch_Mode(o::snitchMode.pick()));
        targets.set(Snitch_Targets(o::snitchTargets.pick()));
    } }
}

pub mod Jackal {
    use crate::prelude::*;
    use tor::Jackal as Net;
    pub use d::Jackal::*;
    picture! { getSidekickButtonSprite = Net::M_getSidekickButtonSprite, buttonSprite, "SidekickButton.png", 115.0 }
    own_fn! { pub fn removeCurrentJackal = call Net::M_removeCurrentJackal; () {
        // C# puts an empty place into the list when there never was a Jackal
        let (all, last) = (formerJackals.get(), jackal.get());
        if !last.is_null() && !all.to_vec().iter().any(|x| x.PlayerId() == last.PlayerId()) { all.add(&last); }
        jackal.clear();
        currentTarget.clear();
        fakeSidekick.clear();
        cooldown.set(o::jackalKillCooldown.float());
        createSidekickCooldown.set(o::jackalCreateSidekickCooldown.float());
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        jackal.clear();
        currentTarget.clear();
        fakeSidekick.clear();
        cooldown.set(o::jackalKillCooldown.float());
        createSidekickCooldown.set(o::jackalCreateSidekickCooldown.float());
        canUseVents.set(o::jackalCanUseVents.on());
        canCreateSidekick.set(o::jackalCanCreateSidekick.on());
        jackalPromotedFromSidekickCanCreateSidekick.set(o::jackalPromotedFromSidekickCanCreateSidekick.on());
        canCreateSidekickFromImpostor.set(o::jackalCanCreateSidekickFromImpostor.on());
        formerJackals.get().clear();
        hasImpostorVision.set(o::jackalAndSidekickHaveImpostorVision.on());
        wasTeamRed.set(false);
        wasImpostor.set(false);
        wasSpy.set(false);
        canSabotageLights.set(o::jackalCanSabotageLights.on());
    } }
}

pub mod Sidekick {
    use crate::prelude::*;
    use tor::Sidekick as Net;
    pub use d::Sidekick::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        sidekick.clear();
        currentTarget.clear();
        cooldown.set(o::jackalKillCooldown.float());
        canUseVents.set(o::sidekickCanUseVents.on());
        canKill.set(o::sidekickCanKill.on());
        promotesToJackal.set(o::sidekickPromotesToJackal.on());
        hasImpostorVision.set(o::jackalAndSidekickHaveImpostorVision.on());
        wasTeamRed.set(false);
        wasImpostor.set(false);
        wasSpy.set(false);
        canSabotageLights.set(o::sidekickCanSabotageLights.on());
    } }
}

pub mod Eraser {
    use crate::prelude::*;
    use tor::Eraser as Net;
    pub use d::Eraser::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "EraserButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        eraser.clear();
        futureErased.set(new());
        currentTarget.clear();
        cooldown.set(o::eraserCooldown.float());
        canEraseAnyone.set(o::eraserCanEraseAnyone.on());
        alreadyErased.set(new());
    } }
}

pub mod Spy {
    use crate::prelude::*;
    use tor::Spy as Net;
    pub use d::Spy::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        spy.clear();
        impostorsCanKillAnyone.set(o::spyImpostorsCanKillAnyone.on());
        canEnterVents.set(o::spyCanEnterVents.on());
        hasImpostorVision.set(o::spyHasImpostorVision.on());
    } }
}

pub mod Trickster {
    use crate::prelude::*;
    use tor::Trickster as Net;
    pub use d::Trickster::*;
    picture! { getPlaceBoxButtonSprite = Net::M_getPlaceBoxButtonSprite, placeBoxButtonSprite, "PlaceJackInTheBoxButton.png", 115.0 }
    picture! { getLightsOutButtonSprite = Net::M_getLightsOutButtonSprite, lightOutButtonSprite, "LightsOutButton.png", 115.0 }
    picture! { getTricksterVentButtonSprite = Net::M_getTricksterVentButtonSprite, tricksterVentButtonSprite, "TricksterVentButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        trickster.clear();
        lightsOutTimer.set(0.0);
        placeBoxCooldown.set(o::tricksterPlaceBoxCooldown.float());
        lightsOutCooldown.set(o::tricksterLightsOutCooldown.float());
        lightsOutDuration.set(o::tricksterLightsOutDuration.float());
        JackInTheBox::UpdateStates();
    } }
}

pub mod Cleaner {
    use crate::prelude::*;
    use tor::Cleaner as Net;
    pub use d::Cleaner::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "CleanButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        cleaner.clear();
        cooldown.set(o::cleanerCooldown.float());
    } }
}

pub mod Warlock {
    use crate::prelude::*;
    use tor::Warlock as Net;
    pub use d::Warlock::*;
    picture! { getCurseButtonSprite = Net::M_getCurseButtonSprite, curseButtonSprite, "CurseButton.png", 115.0 }
    picture! { getCurseKillButtonSprite = Net::M_getCurseKillButtonSprite, curseKillButtonSprite, "CurseKillButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        warlock.clear();
        currentTarget.clear();
        curseVictim.clear();
        curseVictimTarget.clear();
        cooldown.set(o::warlockCooldown.float());
        rootTime.set(o::warlockRootTime.float());
    } }
    own_fn! { pub fn resetCurse = call Net::M_resetCurse; () {
        let button = d::HudManagerStartPatch::warlockCurseButton.get();
        let b = CustomButtonBody::of(&button);
        b.Timer.set(b.MaxTimer.get());
        b.Sprite.set(getCurseButtonSprite());
        b.actionButton.get().cooldownTimerText().set_color(Palette::EnabledColor());
        currentTarget.clear();
        curseVictim.clear();
        curseVictimTarget.clear();
    } }
}

pub mod SecurityGuard {
    use crate::prelude::*;
    use tor::SecurityGuard as Net;
    pub use d::SecurityGuard::*;
    picture! { getCloseVentButtonSprite = Net::M_getCloseVentButtonSprite, closeVentButtonSprite, "CloseVentButton.png", 115.0 }
    picture! { getPlaceCameraButtonSprite = Net::M_getPlaceCameraButtonSprite, placeCameraButtonSprite, "PlaceCameraButton.png", 115.0 }
    own_fn! { pub fn getAnimatedVentSealedSprite = call Net::M_getAnimatedVentSealedSprite; () -> Sprite {
        let ppu = if SubmergedCompatibility::IsSubmerged() { 120.0 } else { 185.0 };
        if lastPPU.get() != ppu {
            animatedVentSealedSprite.clear();
            lastPPU.set(ppu);
        }
        if !animatedVentSealedSprite.get().alive() { animatedVentSealedSprite.set(crate::pictures::load("AnimatedVentSealed.png", ppu)); }
        animatedVentSealedSprite.get()
    } }
    picture! { getStaticVentSealedSprite = Net::M_getStaticVentSealedSprite, staticVentSealedSprite, "StaticVentSealed.png", 160.0 }
    picture! { getFungleVentSealedSprite = Net::M_getFungleVentSealedSprite, fungleVentSealedSprite, "FungleVentSealed.png", 160.0 }
    picture! { getSubmergedCentralUpperSealedSprite = Net::M_getSubmergedCentralUpperSealedSprite, submergedCentralUpperVentSealedSprite, "CentralUpperBlocked.png", 145.0 }
    picture! { getSubmergedCentralLowerSealedSprite = Net::M_getSubmergedCentralLowerSealedSprite, submergedCentralLowerVentSealedSprite, "CentralLowerBlocked.png", 145.0 }
    own_fn! { pub fn getCamSprite = call Net::M_getCamSprite; () -> Sprite {
        if !camSprite.get().alive() { camSprite.set(use_picture(ImageNames::CamsButton)); }
        camSprite.get()
    } }
    own_fn! { pub fn getLogSprite = call Net::M_getLogSprite; () -> Sprite {
        if !logSprite.get().alive() { logSprite.set(use_picture(ImageNames::DoorLogsButton)); }
        logSprite.get()
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        securityGuard.clear();
        ventTarget.clear();
        minigame.clear();
        duration.set(o::securityGuardCamDuration.float());
        maxCharges.set(round(o::securityGuardCamMaxCharges.float()));
        rechargeTasksNumber.set(round(o::securityGuardCamRechargeTasksNumber.float()));
        rechargedTasks.set(round(o::securityGuardCamRechargeTasksNumber.float()));
        charges.set(round(o::securityGuardCamMaxCharges.float()) /2);
        placedCameras.set(0);
        cooldown.set(o::securityGuardCooldown.float());
        totalScrews.set(round(o::securityGuardTotalScrews.float()));
        remainingScrews.set(totalScrews.get());
        camPrice.set(round(o::securityGuardCamPrice.float()));
        ventPrice.set(round(o::securityGuardVentPrice.float()));
        cantMove.set(o::securityGuardNoMove.on());
    } }
}

pub mod Arsonist {
    use crate::prelude::*;
    use tor::Arsonist as Net;
    pub use d::Arsonist::*;
    picture! { getDouseSprite = Net::M_getDouseSprite, douseSprite, "DouseButton.png", 115.0 }
    picture! { getIgniteSprite = Net::M_getIgniteSprite, igniteSprite, "IgniteButton.png", 115.0 }
    own_fn! { pub fn dousedEveryoneAlive = call Net::M_dousedEveryoneAlive; () -> bool {
        let (own, doused) = (arsonist.get(), dousedPlayers.get().to_vec());
        players().all(|x| x == own || x.Data().IsDead() || x.Data().Disconnected() || doused.iter().any(|y| y.PlayerId() == x.PlayerId()))
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        arsonist.clear();
        currentTarget.clear();
        douseTarget.clear();
        triggerArsonistWin.set(false);
        dousedPlayers.set(new());
        hide_icons();
        cooldown.set(o::arsonistCooldown.float());
        duration.set(o::arsonistDuration.float());
    } }
}

pub mod Guesser {
    use crate::prelude::*;
    use tor::Guesser as Net;
    pub use d::Guesser::*;
    own_fn! { pub fn isGuesser = call Net::M_isGuesser; (playerId: u8) -> bool {
        [&niceGuesser, &evilGuesser].iter().any(|g| g.get().alive() && g.get().PlayerId() == playerId)
    } }
    own_fn! { pub fn clear = call Net::M_clear; (playerId: u8) {
        if let Some(g) = [&niceGuesser, &evilGuesser].into_iter().find(|g| g.get().alive() && g.get().PlayerId() == playerId) { g.clear(); }
    } }
    own_fn! { pub fn remainingShots = call Net::M_remainingShots; (playerId: u8, shoot: bool) -> i32 {
        // whoever is not the nice one shoots with the shots of the evil one
        let shots = if niceGuesser.get().alive() && niceGuesser.get().PlayerId() == playerId { &remainingShotsNiceGuesser } else { &remainingShotsEvilGuesser };
        let left = shots.get();
        if shoot { shots.set((left - 1).max(0)); }
        left
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        niceGuesser.clear();
        evilGuesser.clear();
        remainingShotsEvilGuesser.set(round(o::guesserNumberOfShots.float()));
        remainingShotsNiceGuesser.set(round(o::guesserNumberOfShots.float()));
    } }
}

pub mod BountyHunter {
    use crate::prelude::*;
    use tor::BountyHunter as Net;
    pub use d::BountyHunter::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        bountyHunter.clear();
        bounty.clear();
        arrowUpdateTimer.set(0.0);
        bountyUpdateTimer.set(0.0);
        destroy_arrow(&arrow.get());
        arrow.clear();
        if cooldownText.get().alive() { destroy(cooldownText.get().gameObject()); }
        cooldownText.clear();
        hide_icons();
        bountyDuration.set(o::bountyHunterBountyDuration.float());
        bountyKillCooldown.set(o::bountyHunterReducedCooldown.float());
        punishmentTime.set(o::bountyHunterPunishmentTime.float());
        showArrow.set(o::bountyHunterShowArrow.on());
        arrowUpdateIntervall.set(o::bountyHunterArrowUpdateIntervall.float());
    } }
}

pub mod Vulture {
    use crate::prelude::*;
    use tor::Vulture as Net;
    pub use d::Vulture::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "VultureButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        vulture.clear();
        vultureNumberToWin.set(round(o::vultureNumberToWin.float()));
        eatenBodies.set(0);
        cooldown.set(o::vultureCooldown.float());
        triggerVultureWin.set(false);
        canUseVents.set(o::vultureCanUseVents.on());
        showArrows.set(o::vultureShowArrows.on());
        for a in localArrows.get().to_vec() { destroy_arrow(&a); }
        localArrows.set(new());
    } }
}

pub mod Medium {
    use crate::prelude::*;
    use tor::Medium as Net;
    pub use d::Medium::*;
    picture! { getSoulSprite = Net::M_getSoulSprite, soulSprite, "Soul.png", 500.0 }
    picture! { getQuestionSprite = Net::M_getQuestionSprite, question, "MediumButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        medium.clear();
        target.clear();
        soulTarget.clear();
        deadBodies.set(List_Tuple_DeadPlayer_Vector3::new().0);
        futureDeadBodies.set(List_Tuple_DeadPlayer_Vector3::new().0);
        souls.set(new());
        meetingStartTime.set(utc_now());
        cooldown.set(o::mediumCooldown.float());
        duration.set(o::mediumDuration.float());
        oneTimeUse.set(o::mediumOneTimeUse.on());
        chanceAdditionalInfo.set(o::mediumChanceAdditionalInfo.pick() as f32 / 10.0);
    } }
    own_fn! { pub fn getInfo = call Net::M_getInfo; (who: PlayerControl, killer: PlayerControl, deathReason: DeadPlayer_CustomDeathReason) -> Str {
        use Medium_SpecialMediumInfo as I;
        let dead = d::Medium::target.get();
        let own_hand = deathReason != DeadPlayer_CustomDeathReason::LoverSuicide;
        let mut infos = Vec::new();
        let in_love = who == d::Lovers::lover1.get() || who == d::Lovers::lover2.get();
        if killer == who {
            if (who == d::Sheriff::sheriff.get() || who == d::Sheriff::formerSheriff.get()) && own_hand { infos.push(I::SheriffSuicide); }
            if in_love { infos.push(I::PassiveLoverSuicide); }
            if who == d::Thief::thief.get() && own_hand { infos.push(I::ThiefSuicide); }
            if who == d::Warlock::warlock.get() && own_hand { infos.push(I::WarlockSuicide); }
        } else {
            if in_love { infos.push(I::ActiveLoverDies); }
            if who.Data().Role().IsImpostor() && killer.Data().Role().IsImpostor() && d::Thief::formerThief.get() != killer { infos.push(I::ImpostorTeamkill); }
        }
        if who == d::Sidekick::sidekick.get() && (killer == d::Jackal::jackal.get() || d::Jackal::formerJackals.get().to_vec().iter().any(|x| x.PlayerId() == killer.PlayerId())) { infos.push(I::JackalKillsSidekick); }
        if who == d::Lawyer::lawyer.get() && killer == d::Lawyer::target.get() { infos.push(I::LawyerKilledByClient); }
        let of = DeadPlayerBody::of(&dead);
        if of.wasCleaned.get() { infos.push(I::BodyCleaned); }
        let mut msg = if !infos.is_empty() {
            match infos[random(infos.len() as i32) as usize] {
                I::SheriffSuicide => "Yikes, that Sheriff shot backfired.",
                I::WarlockSuicide => "MAYBE I cursed the person next to me and killed myself. Oops.",
                I::ThiefSuicide => "I tried to steal the gun from their pocket, but they were just happy to see me.",
                I::ActiveLoverDies => "I wanted to get out of this toxic relationship anyways.",
                I::PassiveLoverSuicide => "The love of my life died, thus with a kiss I die.",
                I::LawyerKilledByClient => "My client killed me. Do I still get paid?",
                I::JackalKillsSidekick => "First they sidekicked me, then they killed me. At least I don't need to do tasks anymore.",
                I::ImpostorTeamkill => "I guess they confused me for the Spy, is there even one?",
                I::BodyCleaned => "Is my dead body some kind of art now or... aaand it's gone.",
                _ => "",
            }.to_string()
        } else {
            let which = random(4);
            let shade = if Helpers::isLighterColor(of.killerIfExisting.get()) { "lighter" } else { "darker" };
            let name = RoleInfo::GetRolesString(of.player.get(), false, true, false).to_string();
            match which {
                0 if !name.contains("Impostor") && !name.contains("Crewmate") => format!("If my role hasn't been saved, there's no {name} in the game anymore."),
                0 => format!("I was a {name} without another role."),
                1 => format!("I'm not sure, but I guess a {shade} color killed me."),
                2 => format!("If I counted correctly, I died {}s before the next meeting started.", (ms_between(&meetingStartTime.get(), &of.timeOfDeath.get()) / 1000.0).round_ties_even()),
                _ => format!("It seems like my killer is the {}.", RoleInfo::GetRolesString(of.killerIfExisting.get(), false, false, true)),
            }
        };
        if random_unit() < chanceAdditionalInfo.get() as f64 {
            let living: Vec<PlayerControl> = players().filter(|p| !p.Data().IsDead()).collect();
            let many = |n: usize| if n == 1 { "" } else { "s" };
            let (n, who) = match random(3) {
                0 => {
                    use d::RoleInfo as r;
                    let killers = [r::jackal.get(), r::sidekick.get(), r::sheriff.get(), r::thief.get()];
                    let n = living.iter().filter(|p| p.Data().Role().IsImpostor() || RoleInfo::getRoleInfoForPlayer(**p, false).to_vec().first().is_some_and(|i| killers.iter().any(|k| k.same(i)))).count();
                    (n, format!("killer{}", many(n)))
                }
                1 => { let n = living.iter().filter(|p| Helpers::roleCanUseVents(**p)).count(); (n, format!("player{} who can use vents", many(n))) }
                _ => {
                    let n = living.iter().filter(|p| Helpers::isNeutral(**p) && ![d::Jackal::jackal.get(), d::Sidekick::sidekick.get(), d::Thief::thief.get()].contains(p)).count();
                    (n, format!("player{} who {} neutral but cannot kill", many(n), if n == 1 { "is" } else { "are" }))
                }
            };
            msg += &format!("\nWhen you asked, {n} {who}{} still alive", if n == 1 { " was" } else { " were" });
        }
        Str::new(&format!("{}'s Soul:\n{msg}", of.player.get().Data().PlayerName()))
    } }
}

pub mod Lawyer {
    use crate::prelude::*;
    use tor::Lawyer as Net;
    pub use d::Lawyer::*;
    own_fn! { pub fn getTargetSprite = call Net::M_getTargetSprite; () -> Sprite {
        if !targetSprite.get().alive() { targetSprite.set(crate::pictures::load("", 150.0)); }
        targetSprite.get()
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; (clearTarget: bool) {
        lawyer.clear();
        if clearTarget {
            target.clear();
            targetWasGuessed.set(false);
        }
        isProsecutor.set(false);
        triggerProsecutorWin.set(false);
        vision.set(o::lawyerVision.float());
        lawyerKnowsRole.set(o::lawyerKnowsRole.on());
        targetCanBeJester.set(o::lawyerTargetCanBeJester.on());
        canCallEmergency.set(o::lawyerCanCallEmergency.on());
    } }
}

pub mod Pursuer {
    use crate::prelude::*;
    use tor::Pursuer as Net;
    pub use d::Pursuer::*;
    picture! { getTargetSprite = Net::M_getTargetSprite, blank, "PursuerButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        pursuer.clear();
        target.clear();
        blankedList.set(new());
        blanks.set(0);
        notAckedExiled.set(false);
        cooldown.set(o::pursuerCooldown.float());
        blanksNumber.set(round(o::pursuerBlanksNumber.float()));
    } }
}

pub mod Witch {
    use crate::prelude::*;
    use tor::Witch as Net;
    pub use d::Witch::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "SpellButton.png", 115.0 }
    picture! { getSpelledOverlaySprite = Net::M_getSpelledOverlaySprite, spelledOverlaySprite, "SpellButtonMeeting.png", 225.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        witch.clear();
        futureSpelled.set(new());
        currentTarget.clear();
        spellCastingTarget.clear();
        cooldown.set(o::witchCooldown.float());
        cooldownAddition.set(o::witchAdditionalCooldown.float());
        currentCooldownAddition.set(0.0);
        canSpellAnyone.set(o::witchCanSpellAnyone.on());
        spellCastingDuration.set(o::witchSpellCastingDuration.float());
        triggerBothCooldowns.set(o::witchTriggerBothCooldowns.on());
        witchVoteSavesTargets.set(o::witchVoteSavesTargets.on());
    } }
}

pub mod Ninja {
    use crate::prelude::*;
    use tor::Ninja as Net;
    pub use d::Ninja::*;
    picture! { getMarkButtonSprite = Net::M_getMarkButtonSprite, markButtonSprite, "NinjaMarkButton.png", 115.0 }
    picture! { getKillButtonSprite = Net::M_getKillButtonSprite, killButtonSprite, "NinjaAssassinateButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        ninja.clear();
        currentTarget.clear();
        ninjaMarked.clear();
        cooldown.set(o::ninjaCooldown.float());
        knowsTargetLocation.set(o::ninjaKnowsTargetLocation.on());
        traceTime.set(o::ninjaTraceTime.float());
        invisibleDuration.set(o::ninjaInvisibleDuration.float());
        invisibleTimer.set(0.0);
        isInvisble.set(false);
        destroy_arrow(&arrow.get());
        arrow.set(Arrow::new(Color::new(0.0, 0.0, 0.0, 1.0)));
        let shown = ArrowBody::of(&arrow.get()).arrow.get();
        if shown.alive() { shown.SetActive(false); }
    } }
}

pub mod Thief {
    use crate::prelude::*;
    use tor::Thief as Net;
    pub use d::Thief::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        thief.clear();
        suicideFlag.set(false);
        currentTarget.clear();
        formerThief.clear();
        hasImpostorVision.set(o::thiefHasImpVision.on());
        cooldown.set(o::thiefCooldown.float());
        canUseVents.set(o::thiefCanUseVents.on());
        canKillSheriff.set(o::thiefCanKillSheriff.on());
        canStealWithGuess.set(o::thiefCanStealWithGuess.on());
    } }
    own_fn! { pub fn isFailedThiefKill = call Net::M_isFailedThiefKill; (target: PlayerControl, killer: PlayerControl, targetRole: RoleInfo) -> bool {
        use d::RoleInfo as r;
        killer == thief.get() && !target.Data().Role().IsImpostor() && !(targetRole.same(&r::jackal.get()) || targetRole.same(&if canKillSheriff.get() { r::sheriff.get() } else { RoleInfo::NULL }) || targetRole.same(&r::sidekick.get()))
    } }
}

pub mod Trapper {
    use crate::prelude::*;
    use tor::Trapper as Net;
    pub use d::Trapper::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, trapButtonSprite, "Trapper_Place_Button.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        trapper.clear();
        cooldown.set(o::trapperCooldown.float());
        maxCharges.set(round(o::trapperMaxCharges.float()));
        rechargeTasksNumber.set(round(o::trapperRechargeTasksNumber.float()));
        rechargedTasks.set(round(o::trapperRechargeTasksNumber.float()));
        charges.set(round(o::trapperMaxCharges.float()) / 2);
        trapCountToReveal.set(round(o::trapperTrapNeededTriggerToReveal.float()));
        playersOnMap.set(new());
        anonymousMap.set(o::trapperAnonymousMap.on());
        infoType.set(o::trapperInfoType.pick());
        trapDuration.set(o::trapperTrapDuration.float());
    } }
}

pub mod Bomber {
    use crate::prelude::*;
    use tor::Bomber as Net;
    pub use d::Bomber::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "Bomb_Button_Plant.png", 115.0 }
    own_fn! { pub fn clearBomb = call Net::M_clearBomb; (flag: bool) {
        let b = bomb.get();
        if !b.is_null() {
            destroy(BombBody::of(&b).bomb.get());
            destroy(BombBody::of(&b).background.get());
            bomb.clear();
        }
        isPlanted.set(false);
        isActive.set(false);
        if flag { SoundEffectsManager::stop("bombFuseBurning"); }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        clearBomb(false);
        bomber.clear();
        bomb.clear();
        isPlanted.set(false);
        isActive.set(false);
        destructionTime.set(o::bomberBombDestructionTime.float());
        destructionRange.set(o::bomberBombDestructionRange.float() / 10.0);
        hearRange.set(o::bomberBombHearRange.float() / 10.0);
        defuseDuration.set(o::bomberDefuseDuration.float());
        bombCooldown.set(o::bomberBombCooldown.float());
        bombActiveAfter.set(o::bomberBombActiveAfter.float());
        Bomb::clearBackgroundSprite();
    } }
}

pub mod Yoyo {
    use crate::prelude::*;
    use tor::Yoyo as Net;
    pub use d::Yoyo::*;
    picture! { getMarkButtonSprite = Net::M_getMarkButtonSprite, markButtonSprite, "YoyoMarkButtonSprite.png", 115.0 }
    picture! { getBlinkButtonSprite = Net::M_getBlinkButtonSprite, blinkButtonSprite, "YoyoBlinkButtonSprite.png", 115.0 }
    // The Yoyo himself and the ghosts always see a little of it
    own_fn! { pub fn SilhouetteVisibility = call Net::M_SilhouetteVisibility; () -> f32 {
        let v = silhouetteVisibility.get();
        if v == 0.0 && (me() == yoyo.get() || me().Data().IsDead()) { 0.1 } else { v }
    } }
    own_fn! { pub fn markLocation = call Net::M_markLocation; (position: Vector3) {
        markedLocation.set(own::Value::At(position).object());
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        blinkDuration.set(o::yoyoBlinkDuration.float());
        markCooldown.set(o::yoyoMarkCooldown.float());
        markStaysOverMeeting.set(o::yoyoMarkStaysOverMeeting.on());
        hasAdminTable.set(o::yoyoHasAdminTable.on());
        adminCooldown.set(o::yoyoAdminTableCooldown.float());
        silhouetteVisibility.set(o::yoyoSilhouetteVisibility.pick() as f32 / 10.0);
        markedLocation.clear();
    } }
}

pub mod Bait {
    use crate::prelude::*;
    use tor::Bait as Net;
    pub use d::Bait::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        bait.set(new());
        active.set(new());
        reportDelayMin.set(o::modifierBaitReportDelayMin.float());
        reportDelayMax.set(o::modifierBaitReportDelayMax.float());
        if reportDelayMin.get() > reportDelayMax.get() { reportDelayMin.set(reportDelayMax.get()); }
        showKillFlash.set(o::modifierBaitShowKillFlash.on());
    } }
}

pub mod Bloody {
    use crate::prelude::*;
    use tor::Bloody as Net;
    pub use d::Bloody::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        bloody.set(new());
        active.set(new());
        bloodyKillerMap.set(new());
        duration.set(o::modifierBloodyDuration.float());
    } }
}

pub mod AntiTeleport {
    use crate::prelude::*;
    use tor::AntiTeleport as Net;
    pub use d::AntiTeleport::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        antiTeleport.set(new());
        position.set(Vector3::ZERO);
    } }
    own_fn! { pub fn setPosition = call Net::M_setPosition; () {
        let at = position.get();
        if at == Vector3::ZERO { return; }
        let me = me();
        if !antiTeleport.get().to_vec().iter().any(|x| x.PlayerId() == me.PlayerId()) { return; }
        me.NetTransform().RpcSnapTo(Vector2::new(at.x, at.y));
        if SubmergedCompatibility::IsSubmerged() { SubmergedCompatibility::ChangeFloor(at.y > -7.0); }
    } }
}

pub mod Tiebreaker {
    use crate::prelude::*;
    use tor::Tiebreaker as Net;
    pub use d::Tiebreaker::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        tiebreaker.clear();
        isTiebreak.set(false);
    } }
}

pub mod Sunglasses {
    use crate::prelude::*;
    use tor::Sunglasses as Net;
    pub use d::Sunglasses::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        sunglasses.set(new());
        vision.set(o::modifierSunglassesVision.pick() + 1);
    } }
}

pub mod Mini {
    use crate::prelude::*;
    use tor::Mini as Net;
    pub use d::Mini::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        mini.clear();
        triggerMiniLose.set(false);
        growingUpDuration.set(o::modifierMiniGrowingUpDuration.float());
        isGrowingUpInMeeting.set(o::modifierMiniGrowingUpInMeeting.on());
        timeOfGrowthStart.set(utc_now());
    } }
    own_fn! { pub fn growingProgress = call Net::M_growingProgress; () -> f32 {
        (ms_between(&utc_now(), &timeOfGrowthStart.get()) / (growingUpDuration.get() * 1000.0)).clamp(0.0, 1.0)
    } }
    own_fn! { pub fn isGrownUp = call Net::M_isGrownUp; () -> bool {
        growingProgress() == 1.0
    } }
}

pub mod Vip {
    use crate::prelude::*;
    use tor::Vip as Net;
    pub use d::Vip::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        vip.set(new());
        showColor.set(o::modifierVipShowColor.on());
    } }
}

pub mod Invert {
    use crate::prelude::*;
    use tor::Invert as Net;
    pub use d::Invert::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        invert.set(new());
        meetings.set(o::modifierInvertDuration.float() as i32);
    } }
}

pub mod Chameleon {
    use crate::prelude::*;
    use tor::Chameleon as Net;
    pub use d::Chameleon::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        chameleon.set(new());
        lastMoved.set(new());
        holdDuration.set(o::modifierChameleonHoldDuration.float());
        fadeDuration.set(o::modifierChameleonFadeDuration.float());
        minVisibility.set(o::modifierChameleonMinVisibility.pick() as f32 / 10.0);
    } }
    own_fn! { pub fn visibility = call Net::M_visibility; (playerId: u8) -> f32 {
        let mut seen = 1.0;
        if let Some(t) = Some(lastMoved.get()).filter(|m| !m.is_null()).and_then(|m| m.get(&playerId)) {
            let still = engine::time() - t;
            let (hold, fade, min) = (holdDuration.get(), fadeDuration.get(), minVisibility.get());
            if still > hold { seen = if still - hold > fade { min } else { (1.0 - (still - hold) / fade) * (1.0 - min) + min }; }
        }
        if me().Data().IsDead() && seen < 0.1 { 0.1 } else { seen }
    } }
    own_fn! { pub fn update = call Net::M_update; () {
        for p in chameleon.get().to_vec() {
            if p == d::Ninja::ninja.get() && d::Ninja::isInvisble.get() { continue; }
            let animations = p.MyPhysics().Animations();
            if animations.Animator().GetCurrentAnimation() != animations.group().IdleAnim() { lastMoved.get().set(&p.PlayerId(), &engine::time()); }
            let seen = visibility(p.PlayerId());
            let (body, pet) = if p.Data().IsDead() { (0.5, 1.0) } else { (seen, seen) };
            // C# goes on with the next one when a part is missing
            let _ = guard(|| {
                let c = p.cosmetics();
                let fade = |r: SpriteRenderer, a: f32| r.set_color(r.color().alpha(a));
                fade(c.currentBodySprite().BodySprite(), body);
                if DataManager::Settings().Accessibility().ColorBlindMode() { let t = c.colorBlindText(); t.set_color(t.color().alpha(body)); }
                p.SetHatAndVisorAlpha(body);
                fade(c.skin().layer(), body);
                let t = c.nameText();
                t.set_color(t.color().alpha(body));
                for r in c.currentPet().renderers().iter() { fade(r, pet); }
                for r in c.currentPet().shadows().iter() { fade(r, pet); }
            });
        }
    } }
}

pub mod Armored {
    use crate::prelude::*;
    use tor::Armored as Net;
    pub use d::Armored::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        armored.clear();
        isBrokenArmor.set(false);
    } }
}

pub mod Shifter {
    use crate::prelude::*;
    use tor::Shifter as Net;
    pub use d::Shifter::*;
    picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "ShiftButton.png", 115.0 }
    own_fn! { pub fn shiftRole = call Net::M_shiftRole; (player1: PlayerControl, player2: PlayerControl, repeat: bool) {
        // the first role player2 has goes to player1, with `repeat` the one of player1 to player2 as well
        let all = [&d::Mayor::mayor, &d::Portalmaker::portalmaker, &d::Engineer::engineer, &d::Sheriff::sheriff, &d::Deputy::deputy, &d::Lighter::lighter, &d::Detective::detective, &d::TimeMaster::timeMaster, &d::Medic::medic,
            &d::Swapper::swapper, &d::Seer::seer, &d::Hacker::hacker, &d::Tracker::tracker, &d::Snitch::snitch, &d::Spy::spy, &d::SecurityGuard::securityGuard, &d::Guesser::niceGuesser, &d::Medium::medium, &d::Pursuer::pursuer, &d::Trapper::trapper];
        let Some(role) = all.into_iter().find(|r| r.get().alive() && r.get() == player2) else { return };
        if repeat { shiftRole(player2, player1, false); }
        if core::ptr::eq(role, &d::Sheriff::sheriff) && d::Sheriff::formerDeputy.get().alive() && d::Sheriff::formerDeputy.get() == role.get() { d::Sheriff::formerDeputy.set(player1); }
        role.set(player1);
        if core::ptr::eq(role, &d::Medic::medic) && d::Medic::shielded.get().alive() && d::Medic::shielded.get() == player1 && shiftsMedicShield.get() { d::Medic::shielded.set(player2); }
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        shifter.clear();
        currentTarget.clear();
        futureShift.clear();
        shiftsMedicShield.set(o::modifierShifterShiftsMedicShield.on());
    } }
}
