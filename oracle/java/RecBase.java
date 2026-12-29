import forge.LobbyPlayer; import forge.ai.*; import forge.card.*; import forge.card.mana.*; import forge.game.*; import forge.game.card.*; import forge.game.combat.*; import forge.game.keyword.*; import forge.game.player.*; import forge.game.spellability.*; import forge.game.zone.*; import forge.util.MyRandom;
import java.util.*; import java.util.stream.*;
// Shared log and driver. The driver uses the card under test whenever it legally can, else the stock AI plays.
public class RecBase extends PlayerControllerAi {
  static StringBuilder out; static int depth, limit, uses, prios; static String focus; static Random drv; static boolean on;
  RecBase(Game g, Player p, LobbyPlayer l) { super(g, p, l); }
  static String q(Object s) { StringBuilder b = new StringBuilder("\""); for (char c : String.valueOf(s).toCharArray()) { if (c == '"' || c == '\\') b.append('\\').append(c); else if (c < 32) b.append(' '); else b.append(c); } return b.append('"').toString(); }
  static String sa(SpellAbility s) { StringBuilder b = new StringBuilder("{\"sa\":" + (s.getHostCard() == null ? -1 : s.getHostCard().getId()) + ",\"api\":" + q(s.getApi()) + ",\"k\":" + q(s.isTrigger() ? "trig" : s.isLandAbility() ? "land" : s.isSpell() ? "spell" : s.isManaAbility() ? "mana" : "act") + ",\"d\":" + q(s.getMapParams()) + ",\"cost\":" + q(s.getPayCosts()));
    if (s.getXManaCostPaid() != null) b.append(",\"x\":").append(s.getXManaCostPaid());
    if (s.getOptionalCosts().iterator().hasNext()) b.append(",\"opt\":" + q(s.getOptionalCosts())); if (s.getAlternativeCost() != null) b.append(",\"alt\":" + q(s.getAlternativeCost())); if (s.getCardStateName() != null && s.getCardStateName() != CardStateName.Original) b.append(",\"face\":" + q(s.getCardStateName()));
    if (s.getApi() == forge.game.ability.ApiType.Charm) { StringJoiner m = new StringJoiner(",", "[", "]"); for (SpellAbility t = s.getSubAbility(); t != null; t = t.getSubAbility()) m.add(q(t.getMapParams())); b.append(",\"modes\":" + m); }
    for (SpellAbility t = s; t != null; t = t.getSubAbility()) if (t.usesTargeting() && t.isDividedAsYouChoose()) { StringJoiner m = new StringJoiner(",", "[", "]"); for (GameObject x : t.getTargets()) m.add("" + t.getDividedValue(x)); b.append(",\"div\":" + m); }
    b.append(",\"tgt\":["); String c = ""; for (SpellAbility t = s; t != null; t = t.getSubAbility()) { b.append(c).append(t.usesTargeting() ? v(new ArrayList<Object>(t.getTargets())) : "null"); c = ","; }
    return b.append("]}").toString(); }
  static String v(Object o) {
    if (o == null) return "null"; if (o instanceof Card c) return "" + c.getId(); if (o instanceof Player p) return "\"P" + p.getGame().getRegisteredPlayers().indexOf(p) + "\"";
    if (o instanceof Number || o instanceof Boolean) return o.toString(); if (o instanceof SpellAbility s) return sa(s);
    if (o instanceof Map<?, ?> m) return m.entrySet().stream().map(e -> "[" + v(e.getKey()) + "," + v(e.getValue()) + "]").collect(Collectors.joining(",", "[", "]"));
    if (o instanceof PlayerZone z) return q(z.getZoneType());
    if (o instanceof Iterable<?> i) { StringJoiner j = new StringJoiner(",", "[", "]"); for (Object x : i) j.add(v(x)); return j.toString(); }
    if (o instanceof org.apache.commons.lang3.tuple.Pair<?, ?> p) return "[" + v(p.getLeft()) + "," + v(p.getRight()) + "]";
    return q(o); }
  static void ev(String s) { if (on) out.append(out.length() == 0 ? "" : ",").append(s); }
  void log(String m, Object r, Object... a) { if (depth > 0) return; StringJoiner j = new StringJoiner(",", "[", "]"); for (Object x : a) j.add(x instanceof java.util.function.Predicate ? "null" : v(x)); ev("{\"c\":" + q(m) + ",\"by\":" + v(getPlayer()) + ",\"r\":" + v(r) + ",\"a\":" + j + "}"); }
  @Override public CardCollectionView cheatShuffle(CardCollectionView l) { CardCollectionView r = super.cheatShuffle(l); ev("{\"shuffle\":" + v(r) + ",\"p\":" + v(getPlayer()) + "}"); return r; }
  @Override public void declareAttackers(Player p, Combat c) { depth++; try { super.declareAttackers(p, c); } finally { depth--; } StringJoiner j = new StringJoiner(",", "[", "]"); for (Card x : c.getAttackers()) j.add("[" + x.getId() + "," + v(c.getDefenderByAttacker(x)) + "]"); ev("{\"att\":" + j + "}"); }
  @Override public void declareBlockers(Player p, Combat c) { depth++; try { super.declareBlockers(p, c); } finally { depth--; } StringJoiner j = new StringJoiner(",", "[", "]"); for (Card x : c.getAttackers()) for (Card b : c.getBlockers(x)) j.add("[" + b.getId() + "," + x.getId() + "]"); ev("{\"blk\":" + j + "}"); }
  static void paid(SpellAbility s) { if (s == null) return; StringJoiner j = new StringJoiner(",", "[", "]"); for (var m : s.getPayingMana()) j.add("[" + (m.getSourceCard() == null ? -1 : m.getSourceCard().getId()) + "," + m.getColor() + "]"); StringJoiner k = new StringJoiner(",", "[", "]"); if (s.getPaidHash() != null) for (var c : s.getPaidHash().cellSet()) k.add("[" + q(c.getRowKey()) + "," + v(c.getValue()) + "]"); ev("{\"paid\":" + sa(s) + ",\"mana\":" + j + ",\"cost\":" + k + "}"); }
  @Override public boolean playChosenSpellAbility(SpellAbility s) { boolean r = super.playChosenSpellAbility(s); if (!s.isLandAbility()) paid(s); return r; }
  boolean aim(SpellAbility s) { for (SpellAbility u = s; u != null; u = u.getSubAbility()) if (u.usesTargeting()) { final SpellAbility t = u; t.resetTargets(); if (t.getTargetRestrictions().getZone().contains(ZoneType.Stack) && getGame().getStack().isEmpty()) return false; int lo = t.getMinTargets(), hi = t.getMaxTargets(), n = lo + (hi > lo ? drv.nextInt(Math.min(hi - lo, 3) + 1) : 0);
      for (int i = 0; i < n; i++) { List<GameObject> c = new ArrayList<>(t.getTargetRestrictions().getAllCandidates(t)); for (SpellAbilityStackInstance q : getGame().getStack()) c.add(q.getSpellAbility()); c.removeIf(x -> !t.canTarget(x) || t.getTargets().contains(x)); if (c.isEmpty()) break; t.getTargets().add(c.get(drv.nextInt(c.size()))); }
      int k = t.getTargets().size(); if (k < lo) return false; if (t.isDividedAsYouChoose() && k > 0) { int tot = forge.game.ability.AbilityUtils.calculateAmount(t.getHostCard(), t.getParam("DividedAsYouChoose"), t); if (tot < k) return false; int[] d = new int[k]; Arrays.fill(d, 1); for (int i = k; i < tot; i++) d[drv.nextInt(k)]++; int i = 0; for (GameObject x : t.getTargets()) t.addDividedAllocation(x, d[i++]); } } return true; }
  List<SpellAbility> pick() { Player p = getPlayer(); if (uses < 6 && drv.nextInt(4) != 0) for (Card c : p.getGame().getCardsInGame()) { if (!c.getName().equals(focus) || c.getController() != p) continue;
        List<SpellAbility> l = new ArrayList<>(c.getAllPossibleAbilities(p, true)); l.removeIf(SpellAbility::isManaAbility); Collections.shuffle(l, drv);
        for (SpellAbility s : l) { s.setActivatingPlayer(p); if (s.isLandAbility()) { uses++; return List.of(s); } if (s.canPlay() && aim(s) && ComputerUtilCost.canPayCost(s, p, false)) { uses++; return new ArrayList<>(List.of(s)); } } }
    return super.chooseSpellAbilityToPlay(); }
  @Override public List<SpellAbility> chooseSpellAbilityToPlay() { Game g = getGame(); if (g.getPhaseHandler().getTurn() > limit || ++prios > 160) { ev("{\"s\":" + snap(g) + "}"); on = false; g.setGameOver(GameEndReason.Draw); return null; }
    ev("{\"s\":" + snap(g) + "}"); List<SpellAbility> r; depth++; try { r = pick(); } finally { depth--; } ev("{\"by\":" + v(getPlayer()) + ",\"act\":" + (r == null ? "null" : v(r)) + "}"); return r; }
  static String snap(Game g) { StringBuilder b = new StringBuilder("{\"turn\":" + g.getPhaseHandler().getTurn() + ",\"ph\":" + q(g.getPhaseHandler().getPhase()) + ",\"ap\":" + v(g.getPhaseHandler().getPlayerTurn()) + ",\"pr\":" + v(g.getPhaseHandler().getPriorityPlayer()) + ",\"pl\":["); String c = "";
    for (Player p : g.getRegisteredPlayers()) { int at = b.length(); b.append("{\"i\":" + v(p) + ",\"life\":" + p.getLife() + ",\"lands\":" + p.getLandsPlayedThisTurn() + ",\"ctr\":" + v(cnt(p)) + ",\"pool\":" + pool(p) + ",\"lost\":" + p.hasLost()); for (ZoneType z : List.of(ZoneType.Library, ZoneType.Hand, ZoneType.Graveyard, ZoneType.Exile, ZoneType.Command)) b.append(",\"" + z + "\":" + v(p.getCardsIn(z))); b.append("}"); String w = b.substring(at); b.setLength(at); put(b, v(p), w); }
    b.append("],\"st\":["); c = ""; for (SpellAbilityStackInstance i : g.getStack()) { b.append(c).append(sa(i.getSpellAbility())); c = ","; }
    b.append("],\"ob\":["); c = ""; for (Card x : g.getCardsIncludePhasingIn(ZoneType.Battlefield)) put(b, "" + x.getId(), card(x, true));
    for (ZoneType z : List.of(ZoneType.Hand, ZoneType.Graveyard, ZoneType.Exile, ZoneType.Stack, ZoneType.Command, ZoneType.Library)) for (Card x : g.getCardsIn(z)) put(b, "" + x.getId(), card(x, false));
    return b.append("]}").toString(); }
  static String pool(Player p) { int[] n = new int[33]; for (var m : p.getManaPool()) n[m.getColor()]++; return "[" + n[1] + "," + n[2] + "," + n[4] + "," + n[8] + "," + n[16] + "," + (n[32] + n[0]) + "]"; }
  // Snapshots store only what changed since the last one in the same case.
  static final Map<String, String> last = new HashMap<>();
  static void put(StringBuilder b, String key, String val) { if (val.equals(last.put(key, val))) return; if (b.charAt(b.length() - 1) != '[') b.append(','); b.append(val); }
  static List<Object> cnt(GameEntity e) { List<Object> l = new ArrayList<>(); for (var k : e.getCounters().elementSet()) l.add(k + "=" + e.getCounters().count(k)); l.sort(Comparator.comparing(Object::toString)); return l; }
  static String card(Card x, boolean full) { StringBuilder b = new StringBuilder("{\"id\":" + x.getId() + ",\"n\":" + q(x.getName())); if (x.isToken()) b.append(",\"tok\":1"); if (!x.getCounters().isEmpty()) b.append(",\"ctr\":" + v(cnt(x))); if (!full) return b.append("}").toString();
    b.append(",\"o\":" + v(x.getOwner()) + ",\"c\":" + v(x.getController()) + ",\"t\":" + q(x.getType()) + ",\"col\":" + (int) x.getColor().getColor()); if (x.isCreature()) b.append(",\"p\":" + x.getNetPower() + ",\"q\":" + x.getNetToughness()); if (x.isTapped()) b.append(",\"tap\":1"); if (x.isSick()) b.append(",\"sick\":1"); if (x.getDamage() > 0) b.append(",\"dmg\":" + x.getDamage()); if (x.isFaceDown()) b.append(",\"fd\":1"); if (x.isPhasedOut()) b.append(",\"out\":1"); if (x.getEntityAttachedTo() != null) b.append(",\"on\":" + v(x.getEntityAttachedTo()));
    List<String> k = new ArrayList<>(); for (KeywordInterface i : x.getKeywords()) k.add(i.getOriginal()); Collections.sort(k); return b.append(",\"kw\":" + v(k) + "}").toString(); }
}
