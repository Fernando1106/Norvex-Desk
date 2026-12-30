import 'package:dynamic_layouts/dynamic_layouts.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hbb/norvex/peers.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('a row of peer cards fills the list at any window size',
      (tester) async {
    const gap = 12.0;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    for (final (available, columns) in [
      (400.0, 2),
      (511.0, 3),
      (700.0, 4),
      (1633.5, 10)
    ]) {
      tester.view.physicalSize = Size(available, 600);
      await tester.pumpWidget(Directionality(
        textDirection: TextDirection.ltr,
        child: DynamicGridView.builder(
          key: ValueKey(available),
          gridDelegate: const SliverGridDelegateWithWrapping(
              mainAxisSpacing: gap / 2, crossAxisSpacing: gap),
          itemCount: 12,
          itemBuilder: (_, i) => SizedBox(
              key: ValueKey('card $i'),
              width: norvexPeerCardWidth(available, gap),
              height: kNorvexPeerCardHeight),
        ),
      ));
      Rect card(int i) => tester.getRect(find.byKey(ValueKey('card $i')));
      final last = card(columns - 1);
      expect(last.top, card(0).top, reason: '$columns cards in $available');
      expect(card(columns).top, greaterThan(last.top));
      expect(available - gap - last.right, inInclusiveRange(0, columns));
    }
  });
}
