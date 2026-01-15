<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>37. Acount Inquiry - Transaction management status Inactive (seting dari portal)</name>
   <tag></tag>
   <elementGuidId>6cb3d13a-38d7-48d1-a2cc-b15633f1a0a2</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n\t\&quot;receivingAccountEnquiryRequest\&quot;: {\n\t\t\&quot;chargeBearer\&quot;: \&quot;${chargeBearer}\&quot;,\n\t\t\&quot;transactionPurpose\&quot;: \&quot;${transactionPurpose}\&quot;,\n\t\t\&quot;endToEndID\&quot;: \&quot;${endToEndID}\&quot;,\n\t\t\&quot;transactionID\&quot;: \&quot;${transactionID}\&quot;,\n\t\t\&quot;settlementCurrency\&quot;: \&quot;${settlementCurrency}\&quot;,\n\t\t\&quot;requestID\&quot;: \&quot;${requestID}\&quot;,\n\t\t\&quot;requestDate\&quot;: \&quot;${requestDate}\&quot;,\n\t\t\&quot;settlementAmount\&quot;: \&quot;${settlementAmount}\&quot;,\n\t\t\&quot;numberOfTrx\&quot;: \&quot;${numberOfTrx}\&quot;,\n\t\t\&quot;settlementMethod\&quot;: \&quot;${settlementMethod}\&quot;,\n\t\t\&quot;channelType\&quot;: \&quot;${channelType}\&quot;,\n\t\t\&quot;settlementDate\&quot;: \&quot;${settlementDate}\&quot;,\n\t\t\&quot;originatingBIC\&quot;: \&quot;${originatingBIC}\&quot;,\n\t\t\&quot;paymentInfo\&quot;: \&quot;${paymentInfo}\&quot;,\n\t\t\&quot;oriEndToEndID\&quot;: \&quot;${oriEndToEndID}\&quot;,\n\t\t\&quot;receivingBIC\&quot;: \&quot;${receivingBIC}\&quot;,\n\t\t\&quot;creditor\&quot;: {\n\t\t\t\&quot;accountID\&quot;: \&quot;${accountID}\&quot;\n\t\t},\n\t\t\&quot;debitor\&quot;: {\n\t\t\t\&quot;accountID2\&quot;: \&quot;${accountID2}\&quot;\n\t\t}\n\t}\n}&quot;,
  &quot;contentType&quot;: &quot;text/plain&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>f73abc54-c0a7-4a08-9223-fdcfa601476e</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Authorization</name>
      <type>Main</type>
      <value>Basic QWRtaW5pc3RyYXRvcjptYW5hZ2U=</value>
      <webElementGuid>e4663c3d-76de-4e85-b074-5eb7852d56e7</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.4.2</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${url}/invoke/KomiBifastReceivingAE.interfaces:accountEnquiry</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>fc8d4796-5ac1-420f-a19c-1f0793a5e781</id>
      <masked>false</masked>
      <name>Content_Type</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>9722f293-462c-414d-a18b-b12ab2321b6b</id>
      <masked>false</masked>
      <name>chargeBearer</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>94d9f5ce-ba95-4018-9773-58300b006928</id>
      <masked>false</masked>
      <name>transactionPurpose</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>e6764778-c50b-4a1c-830b-c67ef65d7ac9</id>
      <masked>false</masked>
      <name>endToEndID</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>08696e02-8f2c-44fb-8550-b4ce7fc3e0df</id>
      <masked>false</masked>
      <name>transactionID</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>83dcec81-15ac-4dcd-bfa5-57dd80c67806</id>
      <masked>false</masked>
      <name>settlementCurrency</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>04cc22ce-65a4-4c4a-b632-cae8ef8b7c43</id>
      <masked>false</masked>
      <name>requestDate</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>618eeb5c-ccb0-439f-9b28-0d254e37b0dc</id>
      <masked>false</masked>
      <name>settlementAmount</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>34932259-6cbe-408d-ac53-bae036d07be1</id>
      <masked>false</masked>
      <name>numberOfTrx</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>41b6a348-6e43-4b10-9a9b-1906045db25e</id>
      <masked>false</masked>
      <name>settlementMethod</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>0a67a958-db1b-4b81-b773-684d7a4eeb47</id>
      <masked>false</masked>
      <name>channelType</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>f6c7f464-abf3-4913-b5f8-0ffe5f582698</id>
      <masked>false</masked>
      <name>settlementDate</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>61f91969-3d30-4bd5-855c-6ae6306227d8</id>
      <masked>false</masked>
      <name>originatingBIC</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>00eef5ca-cff0-4016-a264-b8e777f29170</id>
      <masked>false</masked>
      <name>paymentInfo</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>884968e4-16ef-4f08-999d-94f5246d7b68</id>
      <masked>false</masked>
      <name>oriEndToEndID</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>170494fd-b94f-4a51-aa36-e678d1d13416</id>
      <masked>false</masked>
      <name>receivingBIC</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>8a407783-6a5d-430d-b561-a5768147bff1</id>
      <masked>false</masked>
      <name>accountID</name>
   </variables>
   <variables>
      <defaultValue>''</defaultValue>
      <description></description>
      <id>b701445d-5e8f-4978-b852-84bebbf70f91</id>
      <masked>false</masked>
      <name>accountID2</name>
   </variables>
   <variables>
      <defaultValue>GlobalVariable.url</defaultValue>
      <description></description>
      <id>5f753ba3-be6e-47cb-baac-fa553b5b471a</id>
      <masked>false</masked>
      <name>url</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
