package pe.androidlink.taptest;
public class Main extends android.app.Activity {
 int score;
 public void onCreate(android.os.Bundle state){
  super.onCreate(state);
  android.widget.Button b=new android.widget.Button(this);
  b.setText("Pulso 0");
  b.setOnClickListener(v->b.setText("Pulso "+(++score)));
  setContentView(b);
 }
}
